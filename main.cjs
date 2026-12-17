const {app,BrowserWindow,ipcMain,dialog,shell,session,Menu,nativeTheme}=require('electron');
const {LanServer}=require('./lan-bundle.cjs');const {FolderBackup}=require('./folder-backup.cjs');
const appearance=require('./appearance.cjs');
const path=require('node:path');const {pathToFileURL}=require('node:url');const {LedgerStore}=require('./store.cjs');
app.setName('MedLedger Local');
let win,store,lan,folderBackup,syncTimer,startupTimer,central,accounts,locked=false;const page=path.join(__dirname,'dist','index.html');const pageURL=pathToFileURL(page).href;
if(!app.requestSingleInstanceLock()){app.quit()}else{
app.on('second-instance',()=>{if(win){if(win.isMinimized())win.restore();win.focus()}});
app.whenReady().then(()=>{
const dataDir=path.join(app.getPath('appData'),'MedLedger Local','data');
try{store=new LedgerStore(dataDir)}catch(e){dialog.showErrorBox('Cannot open clinic records',`MedLedger could not open its local database. Your files have not been reset.\n\n${e.message}`);app.quit();return;}
const initialAppearance=appearance.read(dataDir);
win=new BrowserWindow({width:1360,height:900,minWidth:800,minHeight:600,title:'MedLedger Local',backgroundColor:initialAppearance.theme==='black'?'#000000':(initialAppearance.theme==='dark'||initialAppearance.theme==='system'&&nativeTheme.shouldUseDarkColors)?'#11191e':'#f6f8f6',webPreferences:{preload:path.join(__dirname,'preload.cjs'),nodeIntegration:false,contextIsolation:true,sandbox:true,webSecurity:true}});
Menu.setApplicationMenu(Menu.buildFromTemplate([{label:'MedLedger',submenu:[{role:'quit'}]},{label:'Edit',submenu:[{role:'undo'},{role:'redo'},{type:'separator'},{role:'cut'},{role:'copy'},{role:'paste'},{role:'selectAll'}]},{label:'View',submenu:[{role:'resetZoom'},{role:'zoomIn'},{role:'zoomOut'},{role:'togglefullscreen'}]}]));
session.defaultSession.setPermissionRequestHandler((_wc,_p,cb)=>cb(false));
session.defaultSession.webRequest.onBeforeRequest((details,cb)=>cb({cancel:!details.url.startsWith('file:')&&!details.url.startsWith('data:')&&!details.url.startsWith('blob:')}));
win.webContents.setWindowOpenHandler(()=>({action:'deny'}));win.webContents.on('will-navigate',e=>e.preventDefault());
function register(name,handler){ipcMain.handle(name,async(event,...args)=>{try{if(event.sender!==win.webContents||event.senderFrame!==win.webContents.mainFrame||event.senderFrame.url!==pageURL)throw Error('Untrusted request.');const open=['clinic:appearanceRead','clinic:appearanceSave','clinic:authInfo','clinic:authLogin','clinic:authLogout','clinic:centralInfo','clinic:centralPair','clinic:centralNow'];
if(!open.includes(name)&&!(name==='clinic:backup'&&store.sync.config()?.mode!=='central'))accounts.require();
if(['clinic:restore','clinic:openData','clinic:folderChoose','clinic:folderDisable','clinic:syncSetup'].includes(name)&&accounts.require().role!=='admin')throw Error('Administrator account required.');
return await handler(...args)}catch(e){return {error:e.message||'Unable to complete operation.'}}});}
register('clinic:appearanceRead',()=>appearance.read(dataDir));
register('clinic:appearanceSave',value=>appearance.save(dataDir,value));
register('clinic:medicalFilePut',file=>store.files.put(file));
register('clinic:medicalFileGet',hash=>store.files.get(hash));
register('clinic:sampleDraw',async input=>{accounts.require();if(!accounts.current.token)throw Error('Sign in online to draw a shared list.');await central.sync();if(central.info().pending||!central.info().connected)throw Error('Synchronize pending entries before drawing.');const c=store.sync.config();await central.request(c.url,'/sync/sample-draw',{...input,userToken:accounts.current.token},c.token);await central.sync();return {state:store.read()};});
register('clinic:sampleAdmin',async input=>{const user=accounts.require();if(user.role!=='admin')throw Error('Administrator account required.');if(!accounts.current.token)throw Error('Sign in online to change a shared list.');await central.sync();if(central.info().pending||!central.info().connected)throw Error('Synchronize pending entries before changing the list.');const c=store.sync.config();await central.request(c.url,'/sync/sample-change',{...input,userToken:accounts.current.token},c.token);await central.sync();return {state:store.read()};});
register('clinic:read',()=>store.read());
register('clinic:save',(action,data)=>{if(locked)throw Error('A backup or restore is in progress. Try again shortly.');const os=require('node:os');const user=accounts.require();const account=user.username,operator=user.name;data={...data,operator,staff:operator};store.sync.authProof=accounts.proof();const result=store.save(action,data,null,{source:'Windows',operator,account,role:user.role,device:os.hostname()});folderBackup.changed();central?.sync();return result});
register('clinic:openData',async()=>{const error=await shell.openPath(dataDir);return error?{error}:{ok:true}});
register('clinic:backup',async()=>{if(locked)throw Error('Another operation is in progress.');locked=true;try{const r=await dialog.showSaveDialog(win,{title:'Export clinic backup',defaultPath:'MedLedger-backup-'+new Date().toISOString().slice(0,10)+'.json',filters:[{name:'MedLedger backup',extensions:['json']}]});if(r.canceled)return {canceled:true};store.backupTo(r.filePath);return {ok:true}}finally{locked=false}});
register('clinic:restore',async()=>{if(locked)throw Error('Another operation is in progress.');locked=true;try{const r=await dialog.showOpenDialog(win,{title:'Select MedLedger backup',properties:['openFile'],filters:[{name:'MedLedger backup',extensions:['json']}]});if(r.canceled)return {canceled:true};const state=store.parseBackup(r.filePaths[0]);const confirm=await dialog.showMessageBox(win,{type:'warning',title:'Restore clinic backup?',message:'Replace the records on this PC with this backup?',detail:`The backup contains ${state.employees.length} employees, ${state.medicines.length} medicine batches and ${state.issues.length} dispensing slips. A copy of your current records will be saved in the backups folder first.`,buttons:['Cancel','Restore backup'],defaultId:0,cancelId:0});if(confirm.response!==1)return {canceled:true};lan.stop();const result=store.restore(state);folderBackup.changed();return result}finally{locked=false}});
lan=new LanServer(store,dataDir,()=>{folderBackup.changed();central?.sync();if(win&&!win.isDestroyed())win.webContents.send('clinic:changed')},()=>locked);folderBackup=new FolderBackup(store,dataDir);
register('clinic:lanInfo',()=>lan.info());
register('clinic:lanStart',()=>{throw Error('Legacy phone entry is disabled with shared accounts. Use Android 2.1 with Docker sync.');});
register('clinic:lanStop',()=>lan.stop());
register('clinic:folderInfo',()=>folderBackup.info());
register('clinic:folderChoose',async()=>{const r=await dialog.showOpenDialog(win,{title:'Choose backup-only folder (e.g. Google Drive)',properties:['openDirectory','createDirectory']});if(r.canceled)return {canceled:true};return folderBackup.choose(r.filePaths[0]);});
register('clinic:folderNow',()=>folderBackup.run());
register('clinic:folderDisable',()=>folderBackup.disable());
function exchange(){if(locked)return store.sync.info();const count=store.sync.events().length;const info=store.sync.exchange();if(store.sync.events().length!==count){folderBackup.changed();if(win&&!win.isDestroyed())win.webContents.send('clinic:changed');}return info;}
central=new (require('./central-client.cjs').CentralClient)(store,()=>{folderBackup.changed();if(win&&!win.isDestroyed())win.webContents.send('clinic:changed')});
accounts=require('./accounts-native.cjs').nativeAccounts(store,central);
register('clinic:authInfo',()=>({...accounts.status(),paired:central.info().enabled}));
register('clinic:authLogin',input=>accounts.login(input));
register('clinic:authLogout',()=>{store.sync.authProof=null;return accounts.logout();});
register('clinic:users',()=>accounts.users());
register('clinic:userEdit',input=>accounts.edit(input));
register('clinic:centralInfo',()=>central.info());
register('clinic:centralPair',async input=>{if(locked)throw Error('Another operation is in progress.');locked=true;try{return await central.pair(input)}finally{locked=false}});
register('clinic:centralNow',()=>central.sync());
register('clinic:conflicts',()=>({conflicts:store.sync.info().conflicts}));
register('clinic:resolveConflict',(id,choice,operator)=>{const user=accounts.require();store.sync.authProof=accounts.proof();const result=store.sync.resolve(id,choice,user.name,{account:user.username});folderBackup.changed();central.sync();win.webContents.send('clinic:changed');return result});
register('clinic:syncInfo',()=>store.sync.info());
register('clinic:syncCode',()=>({code:store.sync.code()}));
register('clinic:syncNow',()=>exchange());
register('clinic:syncSetup',async(mode,code)=>{if(locked)throw Error('Another operation is in progress.');if(!['start','join','folder'].includes(mode))throw Error('Invalid sync operation.');locked=true;try{const r=await dialog.showOpenDialog(win,{title:mode==='start'?'Choose an EMPTY folder inside Google Drive for encrypted sync':'Choose the shared MedLedger exchange folder on this PC',properties:['openDirectory','createDirectory']});if(r.canceled)return {canceled:true};const info=mode==='start'?store.sync.start(r.filePaths[0]):mode==='join'?store.sync.join(r.filePaths[0],code):store.sync.choose(r.filePaths[0]);folderBackup.changed();win.webContents.send('clinic:changed');return info;}finally{locked=false}});
register('clinic:syncResolve',(id,choice,operator)=>{if(locked)throw Error('Another operation is in progress.');const user=accounts.require();store.sync.authProof=accounts.proof();const result=store.sync.resolve(id,choice,user.name,{account:user.username});folderBackup.changed();win.webContents.send('clinic:changed');return result;});
syncTimer=setInterval(exchange,15000);syncTimer.unref();startupTimer=setTimeout(exchange,1000);

win.loadFile(page);});
app.on('window-all-closed',()=>app.quit());app.on('will-quit',()=>{if(startupTimer)clearTimeout(startupTimer);if(central)central.close();if(syncTimer)clearInterval(syncTimer);if(lan)lan.stop();if(folderBackup)folderBackup.close();if(store)store.close()});
}
