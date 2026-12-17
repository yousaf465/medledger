const crypto=require('node:crypto');
const {correct,event}=require('./corrections.cjs');
const medical=require('./medical.cjs');
const initial=()=>({medical:[],medicines:[],employees:[],issues:[],movements:[],settings:{hotel:'Hotel Staff Clinic',width:'80'}});
const today=()=>new Intl.DateTimeFormat('en-CA',{timeZone:'Asia/Karachi',year:'numeric',month:'2-digit',day:'2-digit'}).format(new Date());
function clean(x){return typeof x==='string'?x.trim().slice(0,300):''}
function qty(x){const n=Number(x);if(!Number.isSafeInteger(n)||n<1||n>1000000)throw Error('Quantity must be a positive whole number.');return n}
function assert(ok,message){if(!ok)throw Error(message||'The backup is not a valid MedLedger file.');}
function text(x,required=false){assert(typeof x==='string'&&x.length<=300&&(!required||x.trim().length>0));}
function integer(x,min=0){assert(Number.isSafeInteger(x)&&x>=min&&x<=100000000);}
function dateOnly(x){assert(typeof x==='string'&&/^\d{4}-\d{2}-\d{2}$/.test(x)&&!isNaN(Date.parse(x))&&new Date(x).toISOString().slice(0,10)===x,'Enter a valid expiry date.');}
const medicineKey=m=>[m.name,m.strength,m.batch,m.unit].map(v=>v.trim().toLowerCase()).join('\u0000');
function employee(e){assert(e&&typeof e==='object');text(e.id,true);text(e.name,true);text(e.clock,true);text(e.department);}
function medicine(m,synced=false){assert(m&&typeof m==='object');for(const k of ['id','name','batch','unit'])text(m[k],true);text(m.strength);dateOnly(m.expiry);integer(m.stock,synced?-100000000:0);integer(m.minimum);}
function unique(rows,key,fold=false){const a=rows.map(x=>fold?x[key].toLowerCase():x[key]);assert(new Set(a).size===a.length,'Duplicate identifiers found in records.');}
function validate(s){assert(s&&typeof s==='object');for(const k of ['medicines','employees','issues','movements'])assert(Array.isArray(s[k])&&s[k].length<=500000);assert(s.settings&&['58','80'].includes(s.settings.width));text(s.settings.hotel,true);
s.medicines.forEach(m=>medicine(m,s.syncEnabled===true||s.syncArchive===true));s.employees.forEach(employee);unique(s.medicines,'id');unique(s.employees,'id');if(!s.syncEnabled&&!s.syncArchive)unique(s.employees,'clock',true);
s.issues.forEach(r=>{for(const k of ['id','number','staff','hotel'])text(r[k],true);if(r.condition!==undefined)text(r.condition);assert(typeof r.at==='string'&&Number.isFinite(Date.parse(r.at)));employee(r.employee);assert(Array.isArray(r.items)&&r.items.length>=1&&r.items.length<=20);r.items.forEach(i=>{medicine(i,s.syncEnabled===true||s.syncArchive===true);integer(i.quantity,1);text(i.instructions)});unique(r.items,'id');});unique(s.issues,'id');unique(s.issues,'number');
s.movements.forEach(m=>{for(const k of ['id','medicine','batch','staff'])text(m[k],true);assert(['Received','Dispensed','Adjusted'].includes(m.type));assert(typeof m.at==='string'&&Number.isFinite(Date.parse(m.at)));assert(Number.isSafeInteger(m.quantity)&&m.quantity!==0&&Math.abs(m.quantity)<=100000000);if(m.reference!==undefined)text(m.reference);});unique(s.movements,'id');if(s.activity===undefined)s.activity=[];assert(Array.isArray(s.activity));for(const a of s.activity){assert(a&&Array.isArray(a.changes)&&typeof a.at==='string');for(const k of ['id','action','operator','source','device','target'])assert(typeof a[k]==='string');for(const c of a.changes){assert(c&&typeof c.field==='string'&&['string','number'].includes(typeof c.before)&&['string','number'].includes(typeof c.after));}}medical.validateMedical(s);return s;}
function mutate(s,action,data,context={operator:'Unspecified',source:'Local',device:'Unspecified'}){if(!data||typeof data!=='object')throw Error('Missing record details.');const id=crypto.randomUUID(),at=new Date().toISOString();let receipt=null,changes=[];
if(medical.ACTIONS.includes(action)){const record=medical.mutateMedical(s,action,data,context,id,at);const original=s.medical.find(r=>r.kind==='draw'&&r.id===data.drawId);(s.activity ||= []).unshift({id:crypto.randomUUID(),at,action:({medicalConfig:'Update medical settings',medicalProfile:'Update medical profile',hiringOrder:'Order hiring tests',medicalLab:'Record laboratory report',sampleComplete:'Record sample collection',fitnessIssue:'Issue medical fitness',sampleDraw:'Draw monthly sampling list',sampleVoid:'Void monthly sampling list',sampleRemove:'Remove employee from sampling list',sampleRedraw:'Redraw monthly sampling list'})[action],recordId:record.id,target:s.employees.find(e=>e.id===record.employeeId)?.name||medical.TYPES[record.type]||medical.TYPES[original?.type]||'Medical settings',operator:context.operator,source:context.source,device:context.device,account:context.account,reason:['sampleVoid','sampleRemove','sampleRedraw'].includes(action)?data.reason.trim():'',changes:[]});validate(s);return {state:s,receipt:null,medicalRecord:record};}
if(action==='editEmployee'&&s.employees.some(e=>e.id!==data.id&&e.clock.toLowerCase()===clean(data.clock).toLowerCase()))throw Error('This clock ID already exists.');
if(action==='editEmployee'||action==='editMedicine'){changes=correct(s,action,data,context.operator,at);}
else if(action==='medicine'){
const name=clean(data.name),batch=clean(data.batch),expiry=clean(data.expiry),unit=clean(data.unit),strength=clean(data.strength);const stock=qty(data.stock);const minimum=Number(data.minimum);
if(!name||!batch||!unit||!/^\d{4}-\d{2}-\d{2}$/.test(expiry)||!Number.isSafeInteger(minimum)||minimum<0)throw Error('Complete all medicine details.');
s.medicines.push({id,name,batch,expiry,unit,strength,stock,minimum});s.movements.unshift({id,at,type:'Received',medicine:name,batch,quantity:stock,staff:clean(data.staff)||'Opening stock'});
}else if(action==='employee'){
const name=clean(data.name),clock=clean(data.clock),department=clean(data.department);if(!name||!clock)throw Error('Employee name and clock ID are required.');if(s.employees.some((e)=>e.clock.toLowerCase()===clock.toLowerCase()))throw Error('This clock ID already exists.');s.employees.push({id,name,clock,department});
}else if(action==='importEmployees'){
assert(Array.isArray(data.rows)&&data.rows.length>0&&data.rows.length<=20000,'Import 1 to 20,000 employees at a time.');
assert(['skip','update'].includes(data.mode),'Choose how to handle existing clock IDs.');
const seen=new Set();const prepared=data.rows.map((r,i)=>{const name=clean(r.name),clock=clean(r.clock),department=clean(r.department);
assert(name&&clock,'Row '+(i+2)+': employee name and Clock ID are required.');
assert(typeof r.name==='string'&&r.name.length<=120&&typeof r.clock==='string'&&r.clock.length<=50&&typeof r.department==='string'&&r.department.length<=100,'Row '+(i+2)+': field too long or invalid.');
const key=clock.toLowerCase();assert(!seen.has(key),'Duplicate Clock ID in import: '+clock);seen.add(key);return {name,clock,department};});
const existing=new Map(s.employees.map(e=>[e.clock.toLowerCase(),e]));
for(const r of prepared){const old=existing.get(r.clock.toLowerCase());if(old){if(data.mode==='update'){const edits=['name','department'].filter(k=>r[k]!==old[k]).map(k=>({field:k,before:old[k],after:r[k]}));if(edits.length)(s.activity ||= []).unshift(event(s,'editEmployee',{...r,id:old.id,reason:'Excel import'},context,edits,null,at,id));old.name=r.name;old.department=r.department;}}else{const imported={id:crypto.randomUUID(),...r};s.employees.push(imported);(s.activity ||= []).unshift(event(s,'employee',{...imported,reason:'Excel import'},context,[],null,at,id));}}
}else if(action==='importMedicines'){
assert(Array.isArray(data.rows)&&data.rows.length>0&&data.rows.length<=2000,'Import 1 to 2,000 medicine batches at a time.');
const seen=new Set(),prepared=data.rows.map((row,i)=>{
 assert(row&&typeof row==='object'&&!Array.isArray(row),'Row '+(i+2)+': invalid medicine.');
 for(const k of ['name','strength','batch','expiry','unit'])assert(typeof row[k]==='string'&&row[k].length<=300,'Row '+(i+2)+': invalid or oversized '+k+'.');
 const m={name:row.name.trim(),strength:row.strength.trim(),batch:row.batch.trim(),expiry:row.expiry.trim(),unit:row.unit.trim(),stock:row.stock,minimum:row.minimum};
 assert(m.name&&m.batch&&m.unit,'Row '+(i+2)+': medicine name, batch and unit are required.');dateOnly(m.expiry);
 assert(Number.isSafeInteger(m.stock)&&m.stock>=0&&m.stock<=1000000,'Row '+(i+2)+': opening stock must be 0–1,000,000.');
 assert(Number.isSafeInteger(m.minimum)&&m.minimum>=0&&m.minimum<=1000000,'Row '+(i+2)+': low-stock threshold must be 0–1,000,000.');
 const key=medicineKey(m);assert(!seen.has(key),'Duplicate medicine and batch in Excel row '+(i+2)+'.');seen.add(key);return m;
});
const existing=new Set(s.medicines.map(medicineKey));let added=0;
for(const m of prepared){const key=medicineKey(m);if(existing.has(key))continue;existing.add(key);const batch={id:crypto.randomUUID(),...m};s.medicines.push(batch);added++;if(m.stock)s.movements.unshift({id:crypto.randomUUID(),at,type:'Received',medicine:m.name,batch:m.batch,quantity:m.stock,staff:clean(data.staff)||'Excel import',reference:'Excel import'});}
data={count:prepared.length,added,skipped:prepared.length-added};
}else if(action==='restock'){
const m=s.medicines.find((m)=>m.id===data.id);if(!m)throw Error('Medicine not found.');const n=qty(data.quantity);const staff=clean(data.staff);if(!staff)throw Error('Staff name is required.');m.stock+=n;s.movements.unshift({id,at,type:'Received',medicine:m.name,batch:m.batch,quantity:n,staff});
}else if(action==='issue'){
const e=s.employees.find((e)=>e.id===data.employee);const staff=clean(data.staff);if(!e||!staff)throw Error('Select an employee and enter the dispensing staff name.');if(!Array.isArray(data.items)||!data.items.length||data.items.length>20)throw Error('Add at least one medicine.');const seen=new Set();const items=data.items.map((i)=>{if(seen.has(i.id))throw Error('Each batch may appear only once.');seen.add(i.id);const m=s.medicines.find((m)=>m.id===i.id);const n=qty(i.quantity);if(!m)throw Error('Medicine not found.');if(m.expiry<today())throw Error(m.name+' has expired.');if(m.stock<n)throw Error('Insufficient stock of '+m.name);m.stock-=n;return {...m,quantity:n,instructions:clean(i.instructions)}});
receipt={id,number:s.syncEnabled?'RX-'+id:'RX-'+String(s.issues.length+1).padStart(5,'0'),at,employee:{...e},staff,condition:clean(data.condition),items,hotel:s.settings.hotel};s.issues.unshift(receipt);items.forEach((m)=>s.movements.unshift({id:crypto.randomUUID(),at,type:'Dispensed',medicine:m.name,batch:m.batch,quantity:-m.quantity,staff,reference:receipt.number}));
}else if(action==='settings'){const hotel=clean(data.hotel);if(!hotel)throw Error('Hotel name is required.');s.settings={hotel,width:data.width==='58'?'58':'80'};}else throw Error('Unknown action');
(s.activity ||= []).unshift(event(s,action,data,context,changes,receipt,at,id));
validate(s);return {state:s,receipt};}

module.exports={validate,mutate,initial,today,assert};
