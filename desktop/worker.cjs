// Private newline-delimited IPC. Only the Tauri host may launch this process.
const readline=require('node:readline');
const path=require('node:path');
const os=require('node:os');
const {LedgerStore}=require('./store.cjs');
const {FolderBackup}=require('./folder-backup.cjs');
const appearance=require('./appearance.cjs');
const {CentralClient}=require('./central-client.cjs');
const {nativeAccounts}=require('./accounts-native.cjs');

const dataDir=process.argv[2];
if(!path.isAbsolute(dataDir))throw Error('Absolute data directory required');
const store=new LedgerStore(dataDir);
const folderBackup=new FolderBackup(store,dataDir);
const changed=()=>{folderBackup.changed();process.stdout.write(JSON.stringify({event:'changed'})+'\n')};
const central=new CentralClient(store,changed);
const accounts=nativeAccounts(store,central);
let locked=false;
const methods={
 appearanceRead:()=>appearance.read(dataDir),appearanceSave:([v])=>appearance.save(dataDir,v),
 medicalFilePut:([file])=>store.files.put(file),medicalFileGet:([hash])=>store.files.get(hash),
 sampleDraw:async([input])=>{accounts.require();if(!accounts.current.token)throw Error('Sign in online to draw a shared list.');await central.sync();if(central.info().pending||!central.info().connected)throw Error('Synchronize pending entries before drawing.');const c=store.sync.config();await central.request(c.url,'/sync/sample-draw',{...input,userToken:accounts.current.token},c.token);await central.sync();return {state:store.read()};},
 read:()=>store.read(),
 openData:()=>({ok:true}),
 save:([action,data])=>{if(locked)throw Error('A backup or restore is in progress.');const user=accounts.require(),operator=user.name;store.sync.authProof=accounts.proof();const result=store.save(action,{...data,operator,staff:operator},null,{source:'Windows',operator,account:user.username,role:user.role,device:os.hostname()});changed();central.sync().catch(()=>{});return result},
 backup:([file])=>{if(!file)return {canceled:true};store.backupTo(file);return {ok:true}},
 restore:([file])=>{if(!file)return {canceled:true};const state=store.parseBackup(file);const result=store.restore(state);changed();return result},
 lanInfo:()=>({enabled:false}),lanStart:()=>{throw Error('Legacy phone entry is disabled with shared accounts.');},lanStop:()=>({ok:true}),
 folderInfo:()=>folderBackup.info(),folderChoose:([directory])=>directory?folderBackup.choose(directory):{canceled:true},folderNow:()=>folderBackup.run(),folderDisable:()=>folderBackup.disable(),
 authInfo:()=>({...accounts.status(),paired:central.info().enabled}),authLogin:([input])=>accounts.login(input),authLogout:()=>{store.sync.authProof=null;return accounts.logout()},users:()=>accounts.users(),userEdit:([input])=>accounts.edit(input),
 centralInfo:()=>central.info(),centralPair:([input])=>central.pair(input),centralNow:()=>central.sync(),conflicts:()=>({conflicts:store.sync.info().conflicts}),
 resolveConflict:([id,choice])=>{const user=accounts.require();store.sync.authProof=accounts.proof();const result=store.sync.resolve(id,choice,user.name,{account:user.username});changed();central.sync().catch(()=>{});return result},
 syncInfo:()=>store.sync.info(),syncCode:()=>({code:store.sync.code()}),syncNow:()=>{const count=store.sync.events().length;const result=store.sync.exchange();if(store.sync.events().length!==count)changed();return result},
 syncSetup:([mode,code,directory])=>{if(!directory)return {canceled:true};if(!['start','join','folder'].includes(mode))throw Error('Invalid sync operation.');const info=mode==='start'?store.sync.start(directory):mode==='join'?store.sync.join(directory,code):store.sync.choose(directory);changed();return info},
 syncResolve:([id,choice])=>{const user=accounts.require();store.sync.authProof=accounts.proof();const result=store.sync.resolve(id,choice,user.name,{account:user.username});changed();return result}
};
const open=new Set(['appearanceRead','appearanceSave','authInfo','authLogin','authLogout','centralInfo','centralPair','centralNow']);
const admin=new Set(['restore','openData','folderChoose','folderDisable','syncSetup']);
let queue=Promise.resolve();
readline.createInterface({input:process.stdin}).on('line',line=>{queue=queue.then(async()=>{
 let id;try{const request=JSON.parse(line);id=request.id;const method=request.method,args=request.args||[];if(!Object.hasOwn(methods,method))throw Error('Unknown operation.');if(!open.has(method)&&!(method==='backup'&&store.sync.config()?.mode!=='central'))accounts.require();if(admin.has(method)&&accounts.require().role!=='admin')throw Error('Administrator account required.');if(['restore','backup','centralPair','syncSetup'].includes(method)){if(locked)throw Error('Another operation is in progress.');locked=true;}let value;try{value=await methods[method](args)}finally{locked=false;}process.stdout.write(JSON.stringify({id,value})+'\n')}
 catch(e){process.stdout.write(JSON.stringify({id,value:{error:e.message||'Unable to complete operation.'}})+'\n')}
 }).catch(e=>process.stderr.write(String(e)+'\n'))});
const timer=setInterval(()=>{try{const count=store.sync.events().length;store.sync.exchange();if(store.sync.events().length!==count)changed()}catch(e){process.stderr.write(String(e)+'\n')}},15000);timer.unref();
process.on('SIGTERM',()=>{clearInterval(timer);central.close();folderBackup.close();store.close();process.exit(0)});
