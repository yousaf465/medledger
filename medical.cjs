// Append-only employee health records. Monthly draws are serialized by the hub.
const crypto = require('node:crypto');
const TYPES = {blood:'Blood sampling',handNail:'Hand and nail sampling',urine:'Urine drug screening'};
const ACTIONS = ['medicalConfig','medicalProfile','hiringOrder','medicalLab','sampleComplete','fitnessIssue','sampleDraw','sampleVoid','sampleRemove','sampleRedraw'];
const MAX_FILE = 5 * 1024 * 1024;
function assert(ok, message='Invalid medical record.') { if (!ok) throw Error(message); }
function text(value, max=300, required=false) { assert(typeof value==='string' && value.length<=max && (!required || value.trim()), 'Complete the medical record fields.'); return value.trim(); }
function day(value, optional=false) { if(optional && value==='')return value; assert(typeof value==='string' && /^\d{4}-\d{2}-\d{2}$/.test(value) && Number.isFinite(Date.parse(value)) && new Date(value).toISOString().slice(0,10)===value,'Enter a valid date.'); return value; }
const currentMonth=()=>{const parts=new Intl.DateTimeFormat('en',{timeZone:'Asia/Karachi',year:'numeric',month:'2-digit'}).formatToParts(new Date());return parts.find(p=>p.type==='year').value+'-'+parts.find(p=>p.type==='month').value;};
const records=s=>s.medical||[];
function config(s) { return records(s).find(r=>r.kind==='config') || {rotation:'separate',counts:{blood:5,handNail:5,urine:5},hiringTests:['CBC','LFT','RFTs','Hep B','Hep C','HIV','CXR']}; }
function profile(s,id) { return records(s).find(r=>r.kind==='profile'&&r.employeeId===id) || {employeeId:id,status:'active',hiredOn:'',notes:''}; }
function active(s) { return s.employees.filter(e=>profile(s,e.id).status==='active'); }
function order(s,id) { return records(s).find(r=>r.kind==='hiring'&&r.employeeId===id); }
function completed(s,drawId,employeeId) { return records(s).some(r=>r.kind==='completion'&&r.drawId===drawId&&r.employeeId===employeeId); }
function drawChange(s,drawId,operation,employeeId='') { return records(s).find(r=>r.kind==='drawChange'&&r.drawId===drawId&&r.operation===operation&&(operation==='void'||r.employeeId===employeeId)); }
function drawActive(s,draw) { return draw.kind==='draw'&&!drawChange(s,draw.id,'void'); }
function members(s,draw) { return draw.employees.filter(e=>!drawChange(s,draw.id,'remove',e.id)); }
function rotation(s,type) {
 const shared=config(s).rotation==='shared',draws=records(s).filter(r=>drawActive(s,r)&&(shared||r.type===type));
 const cycle=Math.max(1,...draws.map(d=>d.cycle));
 const current=draws.filter(d=>d.cycle===cycle),selected=new Set(current.flatMap(d=>members(s,d).map(e=>e.id))),eligible=active(s);
 const pending=current.flatMap(d=>members(s,d).filter(e=>eligible.some(a=>a.id===e.id)&&!completed(s,d.id,e.id)).map(e=>({draw:d,employee:e})));
 return {cycle,remaining:eligible.filter(e=>!selected.has(e.id)),pending,selected:selected.size,total:eligible.length};
}
function attachment(a) { if(a==null)return; text(a.name,180,true); assert(/^[a-f0-9]{64}$/.test(a.hash),'Invalid attachment identifier.'); assert(['application/pdf','image/jpeg','image/png'].includes(a.mime),'Use a PDF, JPEG or PNG scan.'); assert(Number.isSafeInteger(a.size)&&a.size>0&&a.size<=MAX_FILE,'Each scan must be at most 5 MB.'); }
function validateMedical(s) {
 if(s.medical===undefined)s.medical=[];
 assert(Array.isArray(s.medical)&&s.medical.length<=500000);
 const ids=new Set();
 for(const r of s.medical) {
  text(r.id,300,true);assert(!ids.has(r.id),'Duplicate medical record.');ids.add(r.id);assert(Number.isFinite(Date.parse(r.at)));text(r.actor,120,true);text(r.account,120,true);
  if(r.kind==='config'){assert(['separate','shared'].includes(r.rotation));for(const t of Object.keys(TYPES))assert(Number.isSafeInteger(r.counts?.[t])&&r.counts[t]>=1&&r.counts[t]<=1000,'Monthly counts must be 1–1,000.');assert(Array.isArray(r.hiringTests)&&r.hiringTests.length>0&&r.hiringTests.length<=30);r.hiringTests.forEach(t=>text(t,120,true));assert(new Set(r.hiringTests.map(t=>t.toLowerCase())).size===r.hiringTests.length,'Remove duplicate hiring tests.');}
  else if(r.kind==='draw'){assert(Object.hasOwn(TYPES,r.type));assert(/^\d{4}-(0[1-9]|1[0-2])$/.test(r.month));assert(Number.isSafeInteger(r.cycle)&&r.cycle>0);if(r.department!==undefined)text(r.department,300);if(r.target!==undefined)assert(Number.isSafeInteger(r.target)&&r.target>=1&&r.target<=1000,'Monthly target must be 1–1,000.');assert(Array.isArray(r.employees)&&r.employees.length>0&&r.employees.length<=1000);assert(new Set(r.employees.map(e=>e.id)).size===r.employees.length);for(const e of r.employees)for(const k of ['id','name','clock'])text(e[k],300,true);}
  else if(r.kind==='drawChange'){text(r.drawId,300,true);assert(['void','remove'].includes(r.operation),'Invalid sampling change.');if(r.operation==='remove')text(r.employeeId,300,true);else assert(r.employeeId===undefined,'A void applies to the complete list.');assert(typeof r.reason==='string'&&r.reason.trim().length>=5&&r.reason.length<=500,'Enter a reason of 5–500 characters.');}
  else {
   text(r.employeeId,300,true);assert(s.employees.some(e=>e.id===r.employeeId),'Medical employee no longer exists.');
   if(r.kind==='profile'){assert(['active','inactive'].includes(r.status));day(r.hiredOn,true);text(r.notes,2000);}
   else if(r.kind==='hiring'){assert(Array.isArray(r.tests)&&r.tests.length>0&&r.tests.length<=30);assert(new Set(r.tests.map(t=>t.id)).size===r.tests.length);for(const t of r.tests){text(t.id,300,true);text(t.label,120,true);}day(r.orderedOn);}
   else if(r.kind==='lab'){text(r.label,120,true);day(r.takenOn);text(r.summary,2000);assert(['hiring','blood','handNail','urine','other'].includes(r.purpose));for(const k of ['orderId','testId','drawId'])text(r[k]);attachment(r.file);}
   else if(r.kind==='completion'){text(r.drawId,300,true);day(r.collectedOn);text(r.notes,1000);}
   else if(r.kind==='fitness'){text(r.number,300,true);text(r.orderId,300,true);day(r.assessedOn);day(r.expiresOn,true);assert(!r.expiresOn||r.expiresOn>=r.assessedOn,'Expiry must follow assessment.');assert(['Fit','Fit with restrictions','Temporarily unfit','Unfit'].includes(r.decision));text(r.restrictions,2000);text(r.designation,120,true);text(r.registration,120,true);text(r.hotel,300,true);assert(r.reviewed===true);assert(Array.isArray(r.labIds)&&r.labIds.length>0);for(const k of ['id','name','clock'])text(r.employee?.[k],300,true);assert(r.employee.id===r.employeeId);}
   else throw Error('Unknown medical record type.');
  }
 }
 const byId=new Map(s.medical.map(r=>[r.id,r]));
 const changes=new Set();
 for(const r of s.medical){
  if(r.kind==='drawChange'){const d=byId.get(r.drawId);assert(d?.kind==='draw','Invalid sampling change reference.');assert(r.operation!=='remove'||d.employees.some(e=>e.id===r.employeeId),'Employee is not in the original list.');const key=r.drawId+':'+r.operation+':'+(r.employeeId||'');assert(!changes.has(key),'Duplicate sampling change.');changes.add(key);}
  if(r.kind==='lab'&&r.purpose==='hiring'){const h=byId.get(r.orderId);assert(h?.kind==='hiring'&&h.employeeId===r.employeeId&&h.tests.some(t=>t.id===r.testId),'Invalid hiring result reference.');}
  if(r.kind==='completion'||(r.kind==='lab'&&r.drawId)){const d=byId.get(r.drawId);assert(d?.kind==='draw'&&d.employees.some(e=>e.id===r.employeeId),'Invalid sampling reference.');if(r.kind==='lab')assert(d.type===r.purpose,'Wrong sampling type.');}
  if(r.kind==='fitness'){const h=byId.get(r.orderId),labs=r.labIds.map(id=>byId.get(id));assert(h?.kind==='hiring'&&h.employeeId===r.employeeId&&labs.every(l=>l?.kind==='lab'&&l.employeeId===r.employeeId&&l.orderId===h.id)&&h.tests.every(t=>labs.some(l=>l.testId===t.id)),'Fitness requires the full hiring checklist.');assert(r.decision!=='Fit with restrictions'||r.restrictions.trim(),'Record the work restrictions.');}
 }
 return s;
}
function mutateMedical(s,action,data,context,id,at) {
 const r={id,at,actor:text(context.operator,120,true),account:text(context.account,120,true)};
 const employee=()=>{const e=s.employees.find(e=>e.id===data.employeeId);assert(e,'Select an employee.');r.employeeId=e.id;return e;};
 if(action==='medicalConfig'){
  assert(context.role==='admin','Administrator account required.');
  assert(!records(s).some(x=>x.kind==='draw')||data.rotation===config(s).rotation,'Rotation mode cannot change after sampling starts. This preserves the no-repeat history.');
  Object.assign(r,{kind:'config',rotation:data.rotation,counts:Object.fromEntries(Object.keys(TYPES).map(t=>[t,Number(data.counts?.[t])])),hiringTests:(data.hiringTests||[]).map(t=>text(t,120,true))});
 }else if(action==='medicalProfile'){employee();Object.assign(r,{kind:'profile',status:data.status,hiredOn:day(data.hiredOn||'',true),notes:text(data.notes||'',2000)});
 }else if(action==='hiringOrder'){
  employee();const tests=config(s).hiringTests;assert(tests.length,'Set the hiring laboratory checklist in Medical settings first.');assert(!order(s,r.employeeId),'A hiring checklist already exists. Record results against it.');
  Object.assign(r,{kind:'hiring',orderedOn:day(data.orderedOn),tests:tests.map(label=>({id:crypto.randomUUID(),label}))});
 }else if(action==='medicalLab'){
  employee();Object.assign(r,{kind:'lab',label:text(data.label,120,true),takenOn:day(data.takenOn),summary:text(data.summary||'',2000),purpose:data.purpose,orderId:data.orderId||'',testId:data.testId||'',drawId:data.drawId||'',file:data.file||null});
  if(r.purpose==='hiring'){const o=records(s).find(x=>x.id===r.orderId&&x.kind==='hiring'&&x.employeeId===r.employeeId);assert(o?.tests.some(t=>t.id===r.testId),'Choose a test in this employee’s hiring checklist.');}
  if(r.drawId)assert(records(s).some(d=>drawActive(s,d)&&d.id===r.drawId&&d.type===r.purpose&&members(s,d).some(e=>e.id===r.employeeId)),'Choose an active sampling round containing this employee.');
  assert(r.file||r.summary,'Attach a scanned report or enter the laboratory result.');attachment(r.file);
 }else if(action==='sampleComplete'){
  employee();const draw=records(s).find(d=>d.kind==='draw'&&d.id===data.drawId);assert(draw&&drawActive(s,draw)&&members(s,draw).some(e=>e.id===r.employeeId),'Employee is not in this active sampling round.');assert(!completed(s,draw.id,r.employeeId),'This sample is already marked collected.');
  Object.assign(r,{kind:'completion',drawId:draw.id,collectedOn:day(data.collectedOn),notes:text(data.notes||'',1000)});
 }else if(action==='fitnessIssue'){
  const e=employee();assert(['admin','clinician'].includes(context.role),'A clinician or administrator must review and issue fitness.');assert(data.reviewed===true,'Confirm that you examined the employee and reviewed the hiring results.');
  const o=records(s).find(x=>x.kind==='hiring'&&x.employeeId===r.employeeId&&x.id===data.orderId);assert(o,'Create the hiring checklist first.');
  assert(Array.isArray(data.labIds),'Review the hiring laboratory results.');const labs=data.labIds.map(id=>records(s).find(l=>l.id===id&&l.kind==='lab'&&l.employeeId===r.employeeId&&l.orderId===o.id));assert(labs.every(Boolean)&&o.tests.every(t=>labs.some(l=>l.testId===t.id)),'A result for every hiring test must be reviewed before fitness is issued.');
  if(data.decision==='Fit with restrictions')assert(data.restrictions?.trim(),'Record the work restrictions.');
  Object.assign(r,{kind:'fitness',number:'FIT-'+id,employee:{...e},orderId:o.id,labIds:[...data.labIds],hotel:s.settings.hotel,assessedOn:day(data.assessedOn),expiresOn:day(data.expiresOn||'',true),decision:data.decision,restrictions:text(data.restrictions||'',2000),designation:text(data.designation,120,true),registration:text(data.registration,120,true),reviewed:true});
 }else if(['sampleVoid','sampleRemove','sampleRedraw'].includes(action)){
  assert(context.samplingAuthority===true,'Connect to the Docker server to change a shared sampling list.');assert(context.role==='admin','Administrator account required.');
  const draw=records(s).find(d=>d.kind==='draw'&&d.id===data.drawId);assert(draw&&drawActive(s,draw),'Select an active sampling list.');
  assert(records(s).find(d=>drawActive(s,d)&&d.type===draw.type)?.id===draw.id,'Only the latest list for this sampling type can be changed.');
  const reason=text(data.reason,500,true);assert(reason.length>=5,'Enter a reason of at least 5 characters.');
  if(action==='sampleRemove'){
   const e=members(s,draw).find(e=>e.id===data.employeeId);assert(e,'Select an employee from the active list.');
   assert(!records(s).some(x=>x.drawId===draw.id&&x.employeeId===e.id&&['completion','lab'].includes(x.kind)),'A collection or lab report is recorded for this employee.');
   Object.assign(r,{kind:'drawChange',operation:'remove',drawId:draw.id,employeeId:e.id,reason});
  }else{
   assert(!records(s).some(x=>x.drawId===draw.id&&['completion','lab'].includes(x.kind)),'This list has recorded collections or linked laboratory reports.');
   Object.assign(r,{kind:'drawChange',operation:'void',drawId:draw.id,reason});
  }
  s.medical.unshift(r);
  if(action==='sampleRedraw'){
   assert(draw.month===currentMonth(),'Only the current month can be redrawn.');
   const next=mutateMedical(s,'sampleDraw',{type:draw.type,month:draw.month,department:data.department===undefined?(draw.department||''):data.department,count:data.count===undefined?(draw.target||config(s).counts[draw.type]):data.count},context,crypto.randomUUID(),at);
   return next;
  }
  validateMedical(s);return r;
 }else if(action==='sampleDraw'){
  assert(new Set(s.employees.map(e=>e.clock.toLowerCase())).size===s.employees.length,'Resolve duplicate employee clock IDs before drawing.');assert(context.samplingAuthority===true,'Connect to the Docker server to draw a shared sampling list.');assert(Object.hasOwn(TYPES,data.type),'Choose a sampling type.');assert(data.month===currentMonth(),'Draw lists for the current month (Pakistan time).');
  assert(!records(s).some(d=>drawActive(s,d)&&d.type===data.type&&d.month===data.month),'This month’s list already exists. Open the saved list; it cannot be redrawn.');
  const department=text(data.department||'',300),target=data.count===undefined?config(s).counts[data.type]:data.count;
  assert(Number.isSafeInteger(target)&&target>=1&&target<=1000,'Choose 1–1,000 employees for this month.');
  const pool=rotation(s,data.type);let cycle=pool.cycle,eligible=pool.remaining;
  if(!eligible.length){assert(pool.total,'No active employees.');assert(!pool.pending.length,'Collect outstanding samples before starting the next rotation.');cycle++;eligible=active(s);}
  if(department){assert(active(s).some(e=>e.department.trim().toLowerCase()===department.toLowerCase()),'No active employees in that department.');eligible=eligible.filter(e=>e.department.trim().toLowerCase()===department.toLowerCase());}
  assert(eligible.length,department?'All employees in this department were already selected in this rotation. Choose another department.':'No employees remain in this rotation.');
  const shuffled=[...eligible];for(let i=shuffled.length-1;i>0;i--){const j=crypto.randomInt(i+1);[shuffled[i],shuffled[j]]=[shuffled[j],shuffled[i]];}
  Object.assign(r,{kind:'draw',type:data.type,month:data.month,department,target,cycle,employees:shuffled.slice(0,target).map(e=>({...e}))});
 }else throw Error('Unknown medical action.');
 (s.medical ||= []).unshift(r);validateMedical(s);return r;
}
module.exports={TYPES,ACTIONS,MAX_FILE,config,profile,active,order,completed,rotation,drawChange,drawActive,members,attachment,validateMedical,mutateMedical,currentMonth};
