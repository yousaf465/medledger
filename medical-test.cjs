const {test}=require('node:test'),assert=require('node:assert/strict'),fs=require('node:fs'),os=require('node:os'),path=require('node:path'),crypto=require('node:crypto');
const {LedgerStore}=require('./store.cjs'),{initial,validate}=require('./model.cjs'),M=require('./medical.cjs');
const {createApp}=require('./web/server.cjs'),{CentralClient}=require('./central-client.cjs'),{pairReplica,saveReplica,stateOf,uploadOf,mergeReplica}=require('./replica.cjs');
const actor={operator:'Test Doctor',account:'doctor',role:'admin',source:'Test',device:'Test',samplingAuthority:true};
function clinic(t,n=7){const root=fs.mkdtempSync(path.join(os.tmpdir(),'medical-')),store=new LedgerStore(root);t.after(()=>{store.close();fs.rmSync(root,{recursive:true,force:true})});for(let i=0;i<n;i++)store.save('employee',{name:'Employee '+i,clock:String(i).padStart(4,'0'),department:'Hotel'});return store;}
function month(t,date){t.mock.timers.setTime(new Date(date).getTime());return M.currentMonth();}
const draw=(s,type='blood')=>s.save('sampleDraw',{type,month:M.currentMonth()},null,actor).medicalRecord;
const collect=(s,d)=>d.employees.forEach(e=>s.save('sampleComplete',{employeeId:e.id,drawId:d.id,collectedOn:d.month+'-15'},null,actor));
const pdf=()=>{const bytes=Buffer.from('%PDF-1.4\nTest laboratory report\n%%EOF');return {hash:crypto.createHash('sha256').update(bytes).digest('hex'),mime:'application/pdf',size:bytes.length,data:bytes.toString('base64')};};
test('Admin changes to sampling lists retain reasons and correct the rotation without losing audit records',t=>{
 t.mock.timers.enable({apis:['Date'],now:new Date('2026-01-15T12:00:00Z')});const s=clinic(t,7),original=draw(s),selected=original.employees[0];
 assert.throws(()=>s.save('sampleRemove',{drawId:original.id,employeeId:selected.id,reason:'Correction needed'},null,{...actor,role:'staff'}),/Administrator/);
 assert.throws(()=>s.save('sampleRemove',{drawId:original.id,employeeId:selected.id,reason:'bad'},null,actor),/reason/);
 const removed=s.save('sampleRemove',{drawId:original.id,employeeId:selected.id,reason:'Employee was unavailable'},null,actor).medicalRecord;
 assert.equal(removed.reason,'Employee was unavailable');assert(M.rotation(s.read(),'blood').remaining.some(e=>e.id===selected.id));
 assert.throws(()=>s.save('sampleRemove',{drawId:original.id,employeeId:selected.id,reason:'Repeat removal'},null,actor),/active list/);
 const redraw=s.save('sampleRedraw',{drawId:original.id,reason:'Sampling list entered in error',count:2},null,actor).medicalRecord;
 assert.equal(redraw.kind,'draw');assert.equal(redraw.employees.length,2);assert(!M.drawActive(s.read(),original));assert.equal(s.read().medical.find(r=>r.id===original.id).employees.length,5);
 assert.equal(M.drawChange(s.read(),original.id,'void').reason,'Sampling list entered in error');
 assert.throws(()=>s.save('sampleRedraw',{drawId:redraw.id,reason:'Invalid target must roll back',count:0},null,actor),/Choose 1/);
 assert(M.drawActive(s.read(),redraw));
 const other=draw(s,'urine');assert(M.drawActive(s.read(),other));
 s.save('sampleVoid',{drawId:redraw.id,reason:'Whole list cancelled'},null,actor);assert(!M.drawActive(s.read(),redraw));assert(M.drawActive(s.read(),other));
});
test('Collected samples and linked reports protect their sampling selections',t=>{
 t.mock.timers.enable({apis:['Date'],now:new Date('2026-01-15T12:00:00Z')});const s=clinic(t),d=draw(s),e=d.employees[0];
 s.save('sampleComplete',{drawId:d.id,employeeId:e.id,collectedOn:'2026-01-15'},null,actor);
 assert.throws(()=>s.save('sampleRemove',{drawId:d.id,employeeId:e.id,reason:'Attempt to remove collected'},null,actor),/collection or lab/);
 assert.throws(()=>s.save('sampleVoid',{drawId:d.id,reason:'Attempt to delete completed'},null,actor),/recorded collections/);
 assert.throws(()=>s.save('sampleRedraw',{drawId:d.id,reason:'Attempt to redraw completed'},null,actor),/recorded collections/);
 assert(M.drawActive(s.read(),d));
});
function result(s,id,extra={}){return s.save('medicalLab',{employeeId:id,purpose:'other',label:'Lab test',takenOn:'2026-12-01',summary:'Result entered',...extra},null,actor).medicalRecord;}
test('Existing clinic snapshots migrate without losing dispensing records; hiring defaults match the requested panel',()=>{const s=initial();delete s.medical;validate(s);assert.deepEqual(s.medical,[]);assert.deepEqual(M.config(s).hiringTests,['CBC','LFT','RFTs','Hep B','Hep C','HIV','CXR']);});
test('Random selection has no repeats; partial last batch; pending collections block the next rotation',t=>{
 t.mock.timers.enable({apis:['Date'],now:new Date('2026-01-15T12:00:00Z')});const s=clinic(t);const a=draw(s);assert.equal(a.employees.length,5);assert.equal(new Set(a.employees.map(e=>e.id)).size,5);assert.throws(()=>draw(s),/already exists/);
 month(t,'2026-02-15');const b=draw(s);assert.equal(b.employees.length,2);assert.equal(new Set([...a.employees,...b.employees].map(e=>e.id)).size,7);
 month(t,'2026-03-15');assert.throws(()=>draw(s),/outstanding/);collect(s,a);assert.throws(()=>draw(s),/outstanding/);collect(s,b);const c=draw(s);assert.equal(c.cycle,2);assert.equal(c.employees.length,5);
});
test('Each sample type has an independent rotation; new hires join remaining pool and inactive employees are excluded',t=>{
 t.mock.timers.enable({apis:['Date'],now:new Date('2026-01-15')});const s=clinic(t,2),inactive=s.read().employees[0];s.save('medicalProfile',{employeeId:inactive.id,status:'inactive',hiredOn:'2026-01-01',notes:'Left'},null,actor);
 const a=draw(s,'blood'),b=draw(s,'handNail'),c=draw(s,'urine');for(const d of [a,b,c])assert.deepEqual(d.employees.map(e=>e.id),[s.read().employees[1].id]);
 s.save('employee',{name:'New hire',clock:'9999',department:''});month(t,'2026-02-15');const next=draw(s);assert.equal(next.cycle,1);assert.equal(next.employees[0].name,'New hire');assert.equal(M.rotation(s.read(),'blood').pending.length,2);
});
test('Monthly sampling filters one department and uses an editable count without repeating the type rotation',t=>{
 t.mock.timers.enable({apis:['Date'],now:new Date('2026-01-15T12:00:00Z')});const s=clinic(t,0);
 for(let i=0;i<4;i++)s.save('employee',{name:'Kitchen '+i,clock:'K'+i,department:'Kitchen'});
 for(let i=0;i<3;i++)s.save('employee',{name:'Service '+i,clock:'S'+i,department:'Service'});
 const a=s.save('sampleDraw',{type:'blood',month:M.currentMonth(),department:'Kitchen',count:2},null,actor).medicalRecord;
 assert.equal(a.target,2);assert.equal(a.employees.length,2);assert(a.employees.every(e=>e.department==='Kitchen'));
 month(t,'2026-02-15');const b=s.save('sampleDraw',{type:'blood',month:M.currentMonth(),department:'Kitchen',count:3},null,actor).medicalRecord;
 assert.equal(b.employees.length,2);assert.equal(new Set([...a.employees,...b.employees].map(e=>e.id)).size,4);
 month(t,'2026-03-15');assert.throws(()=>s.save('sampleDraw',{type:'blood',month:M.currentMonth(),department:'Kitchen',count:1},null,actor),/already selected/);
 const c=s.save('sampleDraw',{type:'blood',month:M.currentMonth(),department:'Service',count:1},null,actor).medicalRecord;
 assert.equal(c.employees.length,1);assert.equal(c.employees[0].department,'Service');
 assert.equal(s.save('sampleDraw',{type:'urine',month:M.currentMonth(),department:'Kitchen',count:1},null,actor).medicalRecord.employees.length,1);
});
test('Sampling draw is server-only, current-month only, idempotent after restart, and preserves all failed writes',t=>{
 const s=clinic(t),before=s.read();assert.throws(()=>s.save('sampleDraw',{type:'blood',month:M.currentMonth()},null,{...actor,samplingAuthority:false}),/Docker/);assert.throws(()=>s.save('sampleDraw',{type:'blood',month:'2000-01'},null,actor),/current month/);assert.deepEqual(s.read(),before);
 const id=crypto.randomUUID(),data={type:'blood',month:M.currentMonth()};s.save('sampleDraw',data,id,actor);s.save('sampleDraw',data,id,actor);assert.equal(s.read().medical.filter(r=>r.kind==='draw').length,1);
});
test('Hiring checklists retain their ordered tests; fitness needs complete reviewed results and a clinician role',t=>{
 const s=clinic(t,1),employeeId=s.read().employees[0].id;
 const o=s.save('hiringOrder',{employeeId,orderedOn:'2026-12-01'},null,actor).medicalRecord;
 s.save('medicalConfig',{rotation:'separate',counts:{blood:3,handNail:2,urine:1},hiringTests:['CBC','Additional test']},null,actor);assert.equal(M.order(s.read(),employeeId).tests.length,7);
 const input={employeeId,orderId:o.id,labIds:[],assessedOn:'2026-12-02',decision:'Fit',restrictions:'',designation:'Medical Officer',registration:'TEST-123',reviewed:true};
 assert.throws(()=>s.save('fitnessIssue',input,null,actor),/every hiring test/);
 const labs=o.tests.map(t=>result(s,employeeId,{purpose:'hiring',label:t.label,orderId:o.id,testId:t.id}));input.labIds=labs.map(r=>r.id);
 assert.throws(()=>s.save('fitnessIssue',input,null,{...actor,role:'staff'}),/clinician/);
 assert.throws(()=>s.save('fitnessIssue',{...input,reviewed:false},null,actor),/Confirm/);
 assert.throws(()=>s.save('fitnessIssue',{...input,decision:'Fit with restrictions'},null,actor),/restrictions/);
 const certificate=s.save('fitnessIssue',input,null,actor).medicalRecord;assert.equal(certificate.actor,'Test Doctor');assert.equal(certificate.employee.clock,'0000');
 const emp=s.read().employees[0];s.save('editEmployee',{...emp,name:'Corrected name',original:emp,reason:'Correction'},null,actor);assert.equal(s.read().medical.find(r=>r.id===certificate.id).employee.name,'Employee 0');
});
test('Scans enforce type, size and content hash; backup/restore includes exact scan bytes and old JSON backups still load',t=>{
 const s=clinic(t,1),file=pdf();s.files.put(file);result(s,s.read().employees[0].id,{file:{hash:file.hash,name:'Report.pdf',mime:file.mime,size:file.size}});
 assert.throws(()=>s.files.put({...file,data:Buffer.from('broken').toString('base64')}),/integrity/);assert.throws(()=>s.files.put({...file,mime:'text/html'}),/content/);
 const backup=path.join(s.folder,'export.json');s.backupTo(backup);const parsed=s.parseBackup(backup);s.restore(parsed);assert.deepEqual(s.files.get(file.hash),file);assert.equal(s.read().medical.length,1);
});
async function serverFixture(t){const root=fs.mkdtempSync(path.join(os.tmpdir(),'medical-http-')),password=crypto.randomBytes(24).toString('hex'),app=createApp({password,dataDir:root});await new Promise(r=>app.server.listen(0,'127.0.0.1',r));const url='http://127.0.0.1:'+app.server.address().port;
 const req=async(route,data,token,cookie)=>{const native=route.startsWith('/sync/'),response=await fetch(url+route,{method:'POST',headers:{'Content-Type':'application/json',...(native?{'X-MedLedger-Native':'1',...(token?{Authorization:'Bearer '+token}:{})}:{Origin:url,'X-MedLedger-Web':'1',Cookie:cookie||''})},body:JSON.stringify(data)});const value=await response.json();return {status:response.status,value,cookie:response.headers.get('set-cookie')?.split(';')[0]};};
 t.after(async()=>{await app.close();fs.rmSync(root,{recursive:true,force:true});});return {root,app,url,password,req};
}
test('Two connected clients cannot generate competing monthly lists; forged offline draws are rejected',async t=>{
 const f=await serverFixture(t);for(let i=0;i<8;i++)f.app.store.save('employee',{name:'Employee '+i,clock:String(i),department:''});
 const cookies=await Promise.all([f.req('/api/login',{username:'admin',password:f.password}),f.req('/api/login',{username:'admin',password:f.password})]);
 const draws=await Promise.all(cookies.map(c=>f.req('/api/save',{action:'sampleDraw',requestId:crypto.randomUUID(),data:{type:'blood',month:M.currentMonth()}},null,c.cookie)));assert.deepEqual(draws.map(d=>d.status).sort(),[200,400]);assert.equal(f.app.store.read().medical.filter(r=>r.kind==='draw').length,1);
 const remote=(await f.req('/sync/pair',{username:'admin',password:f.password,name:'Android'})).value;const login=(await f.req('/sync/user-login',{username:'admin',password:f.password},remote.token)).value;
 const device=pairReplica(null,remote,f.url,'Android'),identity={user:login.user,lease:login.lease};let r=saveReplica(device,'medicalProfile',{employeeId:remote.state.employees[0].id,status:'active',hiredOn:'',notes:''},identity);
 r.doc.events.at(-1).delta.append.medical=[{...f.app.store.read().medical.find(r=>r.kind==='draw'),id:crypto.randomUUID()}];const response=await f.req('/sync/exchange',uploadOf(r.doc),remote.token);assert.equal(response.status,400);assert.match(response.value.error,/server/);
});
test('Android offline lab records and separate scan files synchronize to Windows without duplication',async t=>{
 const f=await serverFixture(t);f.app.store.save('employee',{name:'Employee',clock:'001',department:'Hotel'});const remote=(await f.req('/sync/pair',{username:'admin',password:f.password,name:'Android'})).value,login=(await f.req('/sync/user-login',{username:'admin',password:f.password},remote.token)).value;
 let doc=pairReplica(null,remote,f.url,'Android');const file=pdf(),employeeId=remote.state.employees[0].id;
 doc=saveReplica(doc,'medicalLab',{employeeId,purpose:'other',label:'CBC',takenOn:'2026-12-01',summary:'See scan',file:{hash:file.hash,mime:file.mime,size:file.size,name:'CBC.pdf'}},{user:login.user,lease:login.lease}).doc;
 assert.equal((await f.req('/sync/medical-file',{op:'put',file},remote.token)).status,403);
 const batch=uploadOf(doc),exchange=await f.req('/sync/exchange',batch,remote.token);assert.equal(exchange.status,200);doc=mergeReplica(doc,exchange.value);
 assert.equal((await f.req('/sync/medical-file',{op:'put',file},remote.token)).status,200);assert.equal((await f.req('/sync/medical-file',{op:'put',file},remote.token)).status,200);assert.equal((await f.req('/sync/exchange',batch,remote.token)).status,200);
 const winRoot=fs.mkdtempSync(path.join(os.tmpdir(),'medical-windows-')),windows=new LedgerStore(winRoot),client=new CentralClient(windows);try{await client.pair({url:f.url,username:'admin',password:f.password});assert.deepEqual(windows.files.get(file.hash),file);assert.deepEqual(windows.read(),f.app.store.read());assert.equal(windows.read().medical.length,1);assert.equal(stateOf(doc).medical[0].actor,'admin');}finally{client.close();await new Promise(r=>setTimeout(r,20));windows.close();fs.rmSync(winRoot,{recursive:true,force:true})}
 assert.equal((await f.req('/api/medical-file',{op:'get',hash:file.hash})).status,401);assert.equal((await f.req('/sync/medical-file',{op:'get',hash:file.hash},'wrong')).status,401);
});
test('A missing scan does not block available scans or later metadata synchronization',async t=>{
 const f=await serverFixture(t);f.app.store.save('employee',{name:'E',clock:'1',department:''});const id=f.app.store.read().employees[0].id,file=pdf(),missing={...file,hash:'1'.repeat(64)};
 result(f.app.store,id,{file:{hash:missing.hash,mime:file.mime,size:file.size,name:'Waiting.pdf'}});f.app.store.files.put(file,true);result(f.app.store,id,{file:{hash:file.hash,mime:file.mime,size:file.size,name:'Available.pdf'}});
 const dir=fs.mkdtempSync(path.join(os.tmpdir(),'medical-files-client-')),win=new LedgerStore(dir),client=new CentralClient(win);try{await client.pair({url:f.url,username:'admin',password:f.password});assert.equal(client.info().connected,true);assert.equal(client.info().pendingFiles,1);assert.deepEqual(win.files.get(file.hash),file);assert.equal(win.read().medical.length,2);}finally{client.close();await new Promise(r=>setTimeout(r,20));win.close();fs.rmSync(dir,{recursive:true,force:true});}
});
test('Maximum-size scanned file validates without overflowing the parser',()=>{
 const bytes=Buffer.alloc(M.MAX_FILE,32);bytes.write('%PDF-1.4\n');const file={hash:crypto.createHash('sha256').update(bytes).digest('hex'),mime:'application/pdf',size:bytes.length,data:bytes.toString('base64')};assert.equal(require('./medical-files.cjs').validateFile(file).size,M.MAX_FILE);
});
test('Android packaged bridge keeps offline scans across restart and uploads them with the lab journal',{skip:!fs.existsSync(path.join(__dirname,'android/app/src/main/assets/bridge.js'))},async t=>{
 const f=await serverFixture(t);f.app.store.save('employee',{name:'Employee',clock:'001',department:''});
 const vm=require('node:vm');let record={rev:0,doc:null},token='',online=true,context,accountData='{}';const files=new Map();
 const native={accountLoad:()=>accountData,accountSave:raw=>{accountData=raw;return '{}';},fileList:()=>JSON.stringify({files:[...files].map(([hash,f])=>({hash,uploaded:f.uploaded}))}),filePut:(raw,uploaded)=>{const file=require('./medical-files.cjs').validateFile(JSON.parse(raw));files.set(file.hash,{file,uploaded});return '{}';},fileGet:hash=>JSON.stringify(files.get(hash)?.file||{error:'Not downloaded'}),fileMark:hash=>{files.get(hash).uploaded=true;return '{}';},load:()=>JSON.stringify(record),commit:(rev,raw)=>{if(rev!==record.rev)return JSON.stringify({error:'stale'});record={rev:rev+1,doc:JSON.parse(raw)};return '{}';},deviceName:()=> 'Android bridge test',preferences:()=> '{}',savePreferences:()=>{},activate:(_url,key)=>{token=key;return '{}';},ready:()=>{},request:(id,route,raw)=>{setImmediate(async()=>{let result;try{if(!online)throw Error('Disconnected');result=(await f.req('/sync/'+route,JSON.parse(raw),route==='pair'?undefined:token)).value;}catch(e){result={error:e.message};}context.window.__nativeResult(id,JSON.stringify(result));});}};
 const boot=()=>{context=vm.createContext({window:{MedLedgerNative:native},crypto:crypto.webcrypto,TextEncoder,setTimeout,setInterval:()=>0,console});vm.runInContext(fs.readFileSync(path.join(__dirname,'android/app/src/main/assets/bridge.js'),'utf8'),context);return context.window.clinic;};
 let api=boot();await api.centralPair({url:f.url,username:'admin',password:f.password});await api.authLogin({username:'admin',password:f.password});online=false;const file=pdf();await api.medicalFilePut(file);const employeeId=(await api.read()).employees[0].id;
 const r=await api.save('medicalLab',{employeeId,purpose:'other',label:'CBC',takenOn:'2026-12-01',summary:'See attached scan',file:{hash:file.hash,mime:file.mime,size:file.size,name:'CBC.pdf'}});assert(!r.error,r.error);await new Promise(r=>setTimeout(r,30));assert.equal(record.doc.pending.length,1);assert.equal(files.get(file.hash).uploaded,false);
 api=boot();await api.authLogin({username:'admin',password:f.password,offline:true});await new Promise(r=>setTimeout(r,30));assert.equal((await api.medicalFileGet(file.hash)).data,file.data);online=true;const info=await api.centralNow();assert.equal(info.connected,true);assert.equal(info.pendingFiles,0);assert.equal(record.doc.pending.length,0);assert.deepEqual(f.app.store.files.get(file.hash),file);assert.equal(f.app.store.read().medical.length,1);
});
