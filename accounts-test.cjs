const {test}=require('node:test'),assert=require('node:assert/strict'),fs=require('node:fs'),os=require('node:os'),path=require('node:path'),crypto=require('node:crypto');
const {createApp}=require('./web/server.cjs'),{LedgerStore}=require('./store.cjs'),{CentralClient}=require('./central-client.cjs'),{nativeAccounts}=require('./accounts-native.cjs');
const {pairReplica,saveReplica,stateOf,uploadOf,mergeReplica}=require('./replica.cjs');
async function fixture(){const dir=fs.mkdtempSync(path.join(os.tmpdir(),'ml-users-')),password='Recovery-'+crypto.randomBytes(12).toString('hex'),app=createApp({dataDir:path.join(dir,'server'),password});await new Promise(r=>app.server.listen(0,'127.0.0.1',r));const url='http://127.0.0.1:'+app.server.address().port;const store=new LedgerStore(path.join(dir,'pc')),central=new CentralClient(store),accounts=nativeAccounts(store,central);clearInterval(central.timer);await central.pair({url,username:'admin',password});
async function call(route,body,token,cookie){const res=await fetch(url+route,{method:body?'POST':'GET',headers:{'Content-Type':'application/json',...(route.startsWith('/sync/')?{'X-MedLedger-Native':'1',Authorization:'Bearer '+token}:{Origin:url,'X-MedLedger-Web':'1',...(cookie?{Cookie:cookie}:{})})},body:body?JSON.stringify(body):undefined});return {code:res.status,body:await res.json(),cookie:res.headers.get('set-cookie')?.split(';')[0]};}
return {dir,app,store,central,accounts,url,password,call,async close(){central.close();await new Promise(r=>setTimeout(r,40));store.close();await app.close();fs.rmSync(dir,{recursive:true,force:true});}}}
test('Shared users: admin management, staff restrictions, server-enforced names, password reset and disabled sessions',async()=>{const f=await fixture();try{
 await f.accounts.login({username:'admin',password:f.password});const created=await f.accounts.edit({username:'nurse.one',name:'Nurse One',password:'Nurse-password-1234',role:'staff',enabled:true});const nurse=created.users.find(x=>x.username==='nurse.one');assert(nurse);assert(!('verifier' in nurse));
 await f.accounts.login({username:'nurse.one',password:'Nurse-password-1234'});assert.equal(f.accounts.require().name,'Nurse One');await assert.rejects(()=>f.accounts.users(),/Administrator/);
 const login=await f.call('/api/login',{username:'nurse.one',password:'Nurse-password-1234'});assert.equal(login.code,200);
 const r=await f.call('/api/save',{action:'employee',data:{name:'Employee',clock:'1',department:'',operator:'Fake'},requestId:crypto.randomUUID()},null,login.cookie);assert.equal(r.body.state.activity[0].operator,'Nurse One');assert.equal(r.body.state.activity[0].account,'nurse.one');
 const no=await f.call('/api/users-edit',{username:'evil',name:'Evil',password:'password-123456',role:'admin'},null,login.cookie);assert.equal(no.code,403);
 await f.accounts.login({username:'admin',password:f.password});await f.accounts.edit({...nurse,password:'Updated-password-1234'});
 const rejected=await f.call('/api/state',null,null,login.cookie);assert.equal(rejected.code,401);
 await assert.rejects(()=>f.accounts.login({username:'nurse.one',password:'Nurse-password-1234'}),/Incorrect/);
 await assert.rejects(()=>f.accounts.login({username:'nurse.one',password:'Nurse-password-1234',offline:true}),/online once/);
 await f.accounts.login({username:'nurse.one',password:'Updated-password-1234'});
 await f.accounts.login({username:'admin',password:f.password});await f.accounts.edit({...nurse,enabled:false});
 await assert.rejects(()=>f.accounts.login({username:'nurse.one',password:'Updated-password-1234'}),/disabled/);
}finally{await f.close();}});
test('Offline credentials survive restart, wrong password fails, expiry and reconnect disable access',async()=>{const f=await fixture();try{
 await f.accounts.login({username:'admin',password:f.password});f.accounts.logout();
 const restored=nativeAccounts(f.store,f.central);await restored.login({username:'admin',password:f.password,offline:true});assert(restored.status().offline);
 await assert.rejects(()=>restored.login({username:'admin',password:'wrong-password',offline:true}),/Incorrect/);
 await restored.login({username:'admin',password:f.password,offline:true});restored.directory([{...restored.require(),enabled:false}]);assert.equal(restored.status().user,null);
 await assert.rejects(()=>restored.login({username:'admin',password:f.password,offline:true}),/online once/);
 await restored.login({username:'admin',password:f.password});const d=restored.data();Object.values(d.entries).forEach(e=>e.expires=Date.now()-1);restored.host.save(d);restored.logout();
 await assert.rejects(()=>restored.login({username:'admin',password:f.password,offline:true}),/365 days/);
}finally{await f.close();}});
test('Signed Android offline issue carries the user; name tampering rejected; queued history survives account disabling',async()=>{const f=await fixture();try{
 await f.accounts.login({username:'admin',password:f.password});await f.accounts.edit({username:'nurse.two',name:'Nurse Two',password:'Nurse-password-5678',role:'staff'});
 f.app.store.save('employee',{name:'Employee',clock:'7',department:''});f.app.store.save('medicine',{name:'Stock',batch:'B',expiry:'2099-01-01',unit:'tablets',stock:10,minimum:1,staff:'Receiver'});
 const pair=(await f.call('/sync/pair',{username:'admin',password:f.password,name:'Phone',kind:'Android'})).body;
 let doc=pairReplica(null,pair,f.url,'Phone');const signed=(await f.call('/sync/user-login',{username:'nurse.two',password:'Nurse-password-5678'},pair.token)).body;
 const initial=stateOf(doc);doc=saveReplica(doc,'issue',{employee:initial.employees[0].id,staff:'Someone Else',operator:'Forged',items:[{id:initial.medicines[0].id,quantity:2}]},{user:signed.user,lease:signed.lease}).doc;
 const e=doc.events.at(-1);assert.equal(e.delta.append.issues[0].staff,'Nurse Two');assert.equal(e.delta.append.activity[0].account,'nurse.two');
 const unsigned=JSON.parse(JSON.stringify(doc));delete unsigned.events.at(-1).auth;assert.equal((await f.call('/sync/exchange',uploadOf(unsigned),pair.token)).code,403);
 const bad=JSON.parse(JSON.stringify(doc));bad.events.at(-1).delta.append.issues[0].staff='Forged';assert.equal((await f.call('/sync/exchange',uploadOf(bad),pair.token)).code,400);
 await f.accounts.edit({...signed.user,enabled:false});const uploaded=await f.call('/sync/exchange',uploadOf(doc),pair.token);assert.equal(uploaded.code,200);doc=mergeReplica(doc,uploaded.body);assert.equal(doc.pending.length,0);
 const repeat=await f.call('/sync/exchange',uploadOf(doc),pair.token);assert.equal(repeat.code,200);assert.equal(f.app.store.read().issues.length,1);
}finally{await f.close();}});
test('Recovery administrator remains available; profile change invalidates old sessions and account secrets stay outside backup',async()=>{const f=await fixture();try{
 await f.accounts.login({username:'admin',password:f.password});const admin=f.accounts.require();
 await assert.rejects(()=>f.accounts.edit({...admin,enabled:false}),/recovery administrator/);
 await f.accounts.edit({...admin,name:'Clinic Administrator'});assert.equal(f.accounts.status().user,null);
 await f.accounts.login({username:'admin',password:f.password});assert.equal(f.accounts.require().name,'Clinic Administrator');
 const backup=JSON.stringify(f.app.store.envelope());assert(!backup.includes('verifier'));assert(!backup.includes(f.password));
}finally{await f.close();}});
test('Windows IPC requires sign-in and ignores forged dispenser/operator fields',async()=>{
 const f=await fixture(),vm=require('node:vm'),{createRequire}=require('node:module'),{pathToFileURL}=require('node:url'),handlers=new Map(),events=new Map();let window,done;
 const ready=new Promise(r=>done=r),data=path.join(f.dir,'electron');
 const fake={app:{setName(){},requestSingleInstanceLock:()=>true,on:(n,h)=>events.set(n,h),whenReady:()=>Promise.resolve(),getPath:()=>data,quit(){}},ipcMain:{handle:(n,h)=>handlers.set(n,h)},BrowserWindow:class{constructor(){window=this;this.webContents={mainFrame:{},setWindowOpenHandler(){},on(){},send(){}};}isDestroyed(){return false;}loadFile(p){this.webContents.mainFrame.url=pathToFileURL(p).href;done();}},dialog:{showErrorBox(_t,m){throw Error(m);}},shell:{},session:{defaultSession:{setPermissionRequestHandler(){},webRequest:{onBeforeRequest(){}}}},Menu:{setApplicationMenu(){},buildFromTemplate:x=>x},nativeTheme:{shouldUseDarkColors:false}};
 const actual=createRequire(path.join(__dirname,'main.cjs'));
 const req=name=>name==='electron'?fake:name==='./lan-bundle.cjs'?{LanServer:class{stop(){}info(){return {}}}}:name==='./folder-backup.cjs'?{FolderBackup:class{changed(){}close(){}}}:actual(name);
 vm.runInThisContext('(function(require,__dirname){'+fs.readFileSync(path.join(__dirname,'main.cjs'),'utf8')+'\n})',{filename:'main-ipc-test.cjs'})(req,__dirname);await ready;
 const call=(n,...args)=>handlers.get('clinic:'+n)({sender:window.webContents,senderFrame:window.webContents.mainFrame},...args);
 try{
  assert.match((await call('read')).error,/Sign in/);
  await call('centralPair',{url:f.url,username:'admin',password:f.password});
  assert.match((await call('save','employee',{name:'Blocked',clock:'0'})).error,/Sign in/);
  const login=await call('authLogin',{username:'admin',password:f.password});assert(login.user);
  const emp=await call('save','employee',{name:'Employee',clock:'88',department:'',operator:'Fake'});
  const med=await call('save','medicine',{name:'Med',batch:'B',expiry:'2099-01-01',unit:'tablets',stock:10,minimum:1,staff:'Fake'});
  const issued=await call('save','issue',{employee:emp.state.employees[0].id,items:[{id:med.state.medicines[0].id,quantity:1}],staff:'Fake',operator:'Fake'});
  assert.equal(issued.receipt.staff,'admin');assert.equal(issued.state.activity[0].account,'admin');
  await call('authLogout');assert.match((await call('read')).error,/Sign in/);
 }finally{events.get('will-quit')();await f.close();}
});
test('Verified native accounts continue locally after Docker stops and retain signed edits for later sync',async()=>{
 const f=await fixture();try{
 await f.accounts.login({username:'admin',password:f.password});
 f.app.store.save('employee',{name:'Offline staff',clock:'B001',department:'Housekeeping'});
 // A background exchange can already be in progress; sync() then returns its
 // current status before that exchange has applied the server's new employee.
 for(let attempt=0;attempt<100&&!f.store.read().employees.some(e=>e.clock==='B001');attempt++){
  await f.central.sync();await new Promise(r=>setTimeout(r,100));
 }
 assert(f.store.read().employees.some(e=>e.clock==='B001'),'The employee must reach the local replica before testing offline edits');
 await f.app.close();f.accounts.logout();
 await f.accounts.login({username:'admin',password:f.password});assert.equal(f.accounts.status().offline,true);
 const actor=f.accounts.require();f.store.sync.authProof=f.accounts.proof();const saved=f.store.save('medicalProfile',{employeeId:f.store.read().employees[0].id,status:'active',hiredOn:'',notes:'Offline'},null,{operator:actor.name,account:actor.username,role:actor.role,device:'Windows',source:'Windows'});assert(saved.state.medical.some(x=>x.notes==='Offline'));assert(f.central.info().pending>0);
 await assert.rejects(()=>f.accounts.login({username:'admin',password:'invalid'}),/Incorrect/);
 }finally{f.central.close();f.store.close();fs.rmSync(f.dir,{recursive:true,force:true});}
});
