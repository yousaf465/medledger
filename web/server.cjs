const http=require('node:http'),fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto');
const {ACTIONS:medicalActions}=require('../medical.cjs');
const {LedgerStore,validate}=require('../store.cjs');
const {ensureHub,snapshot,mergeEvents}=require('../central-core.cjs');
const digest=s=>crypto.createHash('sha256').update(s).digest();
const equal=(a,b)=>crypto.timingSafeEqual(digest(String(a)),digest(String(b)));
function createApp(options={}){
 const password=options.password||process.env.MEDLEDGER_PASSWORD||'',username=options.username||process.env.MEDLEDGER_USERNAME||'admin';
 if(password.length<16||password==='CHANGE-ME-BEFORE-STARTING')throw Error('Set MEDLEDGER_PASSWORD to a unique password of at least 16 characters.');
 const publicURL=options.publicURL??process.env.PUBLIC_URL??'';if(publicURL&&!/^https?:\/\//.test(publicURL))throw Error('PUBLIC_URL must start with http:// or https://');
 const origin=publicURL?new URL(publicURL).origin:null,secure=origin?.startsWith('https:')||false;
 const store=new LedgerStore(options.dataDir||process.env.DATA_DIR||'/data');
 if(store.sync.config()&&store.sync.config().mode!=='hub'){store.close();throw Error('Use a new server data directory. Import a reconciled desktop JSON backup; do not mount a paired desktop database.');}
 const accounts=new (require('../accounts.cjs').Accounts)(store.db,username,password);
 const drive=new (require('../drive-backup.cjs').DriveBackup)(store.db,store.folder,options.drive||{});
 const directory=options.webDir||path.join(__dirname,'..','web-dist'),sessions=new Map(),attempts=new Map(),boot=crypto.randomUUID();let revision=0;
 const rev=()=>boot+':'+revision;
 store.db.exec('CREATE TABLE IF NOT EXISTS sync_devices (device TEXT PRIMARY KEY,name TEXT NOT NULL,kind TEXT NOT NULL,token TEXT NOT NULL,created TEXT NOT NULL)');
 if(!store.db.prepare('PRAGMA table_info(sync_devices)').all().some(c=>c.name==='accounts_required'))store.db.exec('ALTER TABLE sync_devices ADD COLUMN accounts_required INTEGER NOT NULL DEFAULT 0');
 const streams=new Set();
 const broadcast=()=>{revision++;for(const stream of streams)stream.res.write('data: '+rev()+'\n\n');};
 const live=(req,res,authorized)=>{res.writeHead(200,{'Content-Type':'text/event-stream','Cache-Control':'no-cache','Connection':'keep-alive','X-Accel-Buffering':'no'});res.write('data: '+rev()+'\n\n');const stream={res};streams.add(stream);const timer=setInterval(()=>{if(!authorized()){res.end();return;}res.write(': heartbeat\n\n');},15000);timer.unref();req.on('close',()=>{clearInterval(timer);streams.delete(stream);});};
 const json=(res,code,value)=>{res.writeHead(code,{'Content-Type':'application/json; charset=utf-8'});res.end(JSON.stringify(value));};
 const fail=(status,message)=>Object.assign(Error(message),{status});
 async function body(req,max=12*1024*1024){if(!String(req.headers['content-type']).startsWith('application/json'))throw fail(415,'Send JSON.');const chunks=[];let size=0;for await(const chunk of req){size+=chunk.length;if(size>max)throw fail(413,'Request too large.');chunks.push(chunk);}try{return JSON.parse(Buffer.concat(chunks).toString('utf8'));}catch{throw fail(400,'Invalid JSON.');}}
 const expiry=12*60*60*1000;
 const cookie=(value,age)=>`medledger_session=${value}; Path=/; HttpOnly; SameSite=Strict; Max-Age=${age}${secure?'; Secure':''}`;
 const csp="default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; font-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'none'; frame-ancestors 'none'; form-action 'self'";
 const server=http.createServer(async(req,res)=>{
  res.setHeader('Cache-Control','no-store');res.setHeader('X-Content-Type-Options','nosniff');res.setHeader('X-Frame-Options','DENY');res.setHeader('Referrer-Policy','no-referrer');res.setHeader('Content-Security-Policy',csp);
  try{
   const url=new URL(req.url,'http://localhost'),route=url.pathname;
   if(route==='/healthz'&&req.method==='GET')return json(res,200,{ok:true});
   if(req.method==='POST'&&!route.startsWith('/sync/')){
    const expected=origin||'http://'+req.headers.host;
    if(req.headers.origin!==expected||req.headers['x-medledger-web']!=='1')throw fail(403,'Request origin rejected. Check PUBLIC_URL when using a reverse proxy.');
   }
   if(route==='/api/login'&&req.method==='POST'){
    const ip=req.socket.remoteAddress||'unknown',now=Date.now();for(const [key,v] of attempts)if(v.until<now)attempts.delete(key);
    const rate=attempts.get(ip)||{count:0,until:now+60000};if(rate.count>=10)throw fail(429,'Too many login attempts. Wait one minute.');rate.count++;attempts.set(ip,rate);
    const b=await body(req,4096);const signed=accounts.login(b.username,b.password);
    if(sessions.size>=1000)throw fail(429,'Too many sessions. Try again later.');const token=crypto.randomBytes(32).toString('base64url');sessions.set(token,{until:Date.now()+expiry,user:signed.user});res.setHeader('Set-Cookie',cookie(token,expiry/1000));return json(res,200,{ok:true});
   }
   if(route==='/sync/pair'&&req.method==='POST'){
    if(req.headers['x-medledger-native']!=='1'||req.headers.origin)throw fail(403,'Native pairing only.');
    const ip=req.socket.remoteAddress||'unknown',now=Date.now(),rate=attempts.get(ip)||{count:0,until:now+60000};if(rate.until<now){rate.count=0;rate.until=now+60000;}if(++rate.count>10)throw fail(429,'Too many pairing attempts. Wait a minute.');attempts.set(ip,rate);
    const b=await body(req,4096);const signed=accounts.login(b.username,b.password);if(signed.user.role!=='admin')throw fail(403,'An administrator must pair this device.');
    ensureHub(store);let device=b.device;if(device&&!store.db.prepare('SELECT device FROM sync_devices WHERE device=?').get(device))throw fail(409,'Unknown device identity. Preserve local records and recover the original server database.');if(!device)device=crypto.randomUUID();
    const token=crypto.randomBytes(32).toString('base64url');store.db.prepare('INSERT INTO sync_devices(device,name,kind,token,created) VALUES(?,?,?,?,?) ON CONFLICT(device) DO UPDATE SET name=excluded.name,kind=excluded.kind,token=excluded.token').run(device,String(b.name||'Device').slice(0,160),String(b.kind||'Native').slice(0,30),digest(token).toString('hex'),new Date().toISOString());broadcast();return json(res,200,{...snapshot(store,device),token});
   }
   if(route.startsWith('/sync/')){
    if(req.headers.origin||req.headers['x-medledger-native']!=='1')throw fail(403,'Native sync only.');
    const bearer=(req.headers.authorization||'').replace(/^Bearer /,'');const tokenHash=digest(bearer).toString('hex');const device=store.db.prepare('SELECT * FROM sync_devices WHERE token=?').get(tokenHash);if(!device)throw fail(401,'Device pairing expired. Reauthorize using the same server and device.');
    if(route==='/sync/user-login'&&req.method==='POST'){
     const ip=req.socket.remoteAddress||'unknown',now=Date.now();let rate=attempts.get('user:'+ip);if(!rate||rate.until<now)rate={count:0,until:now+60000};attempts.set('user:'+ip,rate);if(++rate.count>10)throw fail(429,'Too many attempts. Wait one minute.');
     const b=await body(req,4096);const signed=accounts.login(b.username,b.password,device.device,ensureHub(store).group);store.db.prepare('UPDATE sync_devices SET accounts_required=1 WHERE device=?').run(device.device);return json(res,200,signed);
    }
    if(['/sync/users-list','/sync/users-edit'].includes(route)&&req.method==='POST'){
     const b=await body(req,4096),actor=accounts.session(b.userToken,device.device);if(actor.role!=='admin')throw fail(403,'Administrator account required.');if(route.endsWith('users-edit')){accounts.edit(actor,b);broadcast();}return json(res,200,{users:accounts.list()});
    }
    if(route==='/sync/medical-file'&&req.method==='POST'){const b=await body(req,8*1024*1024);if(b.op==='put'){if(!store.files.referenced(store.read()).includes(b.file?.hash))throw fail(403,'Synchronize the laboratory record before the scan.');store.files.put(b.file,true);broadcast();return json(res,200,{ok:true});}if(!store.files.referenced(store.read()).includes(b.hash))throw fail(404,'Scan not found.');return json(res,200,store.files.get(b.hash));}
    if(route==='/sync/sample-draw'&&req.method==='POST'){const b=await body(req,4096),actor=accounts.session(b.userToken,device.device);const result=store.save('sampleDraw',b.data,b.requestId,{operator:actor.name,account:actor.username,role:actor.role,source:'Server',device:device.name,samplingAuthority:true});broadcast();return json(res,200,{ok:true,record:result.medicalRecord});}
    if(route==='/sync/sample-change'&&req.method==='POST'){const b=await body(req,4096),actor=accounts.session(b.userToken,device.device);if(actor.role!=='admin')throw fail(403,'Administrator account required.');if(!['sampleVoid','sampleRemove','sampleRedraw'].includes(b.action))throw fail(400,'Unknown sampling change.');const result=store.save(b.action,b.data,b.requestId,{operator:actor.name,account:actor.username,role:actor.role,source:'Server',device:device.name,samplingAuthority:true});broadcast();return json(res,200,{ok:true,record:result.medicalRecord});}
    if(route==='/sync/live'&&req.method==='GET')return live(req,res,()=>!!store.db.prepare('SELECT device FROM sync_devices WHERE token=?').get(tokenHash));
    if(route==='/sync/exchange'&&req.method==='POST'){
     const b=await body(req);const c=ensureHub(store);if(b.group!==c.group)throw fail(409,'Wrong clinic sync group.');if(!Number.isSafeInteger(b.cursor)||b.cursor<0||!Array.isArray(b.events)||b.events.length>200)throw fail(400,'Invalid sync batch.');
     if(b.cursor>Number(store.db.prepare('SELECT COALESCE(MAX(rowid),0) AS n FROM sync_events').get().n))throw fail(409,'Server history moved backwards. Stop entry and recover the server; local records are preserved.');
     if(b.events.some(e=>e.device!==device.device))throw fail(403,'A device can upload only its own events.');for(const e of b.events){if(device.accounts_required&&!e.auth&&!store.db.prepare('SELECT 1 FROM sync_events WHERE id=?').get(e.id))throw fail(403,'This device requires signed user entries. Preserve local records and use app version 2.1.');accounts.checkEvent(e,device.device,c.group);}const added=mergeEvents(store,b.events);if(added)broadcast();
     const rows=store.db.prepare('SELECT rowid,payload FROM sync_events WHERE rowid>? ORDER BY rowid LIMIT 200').all(b.cursor);const cursor=rows.length?Number(rows[rows.length-1].rowid):b.cursor;
     return json(res,200,{accounts:accounts.list(),group:c.group,ack:b.events.map(e=>e.id),events:rows.map(r=>JSON.parse(r.payload)),cursor,more:!!store.db.prepare('SELECT 1 FROM sync_events WHERE rowid>? LIMIT 1').get(cursor)});
    }
    throw fail(404,'Not found.');
   }
   const token=(req.headers.cookie||'').split(';').map(s=>s.trim()).find(s=>s.startsWith('medledger_session='))?.slice(18),session=token&&sessions.get(token);
   const logged=!!session&&session.until>Date.now()&&accounts.valid(session.user);if(session&&!logged)sessions.delete(token);
   if(route.startsWith('/api/')){
    if(!logged)throw fail(401,'Sign in to continue.');
    if(route==='/api/account'&&req.method==='GET')return json(res,200,{user:session.user,offline:false});
    if(route==='/api/users'&&req.method==='GET'){if(session.user.role!=='admin')throw fail(403,'Administrator account required.');return json(res,200,{users:accounts.list()});}
    if(route==='/api/users-edit'&&req.method==='POST'){const b=await body(req,4096);accounts.edit(session.user,b);broadcast();return json(res,200,{users:accounts.list()});}
    if(['/api/import','/api/revoke','/api/devices','/api/drive-backup'].includes(route)&&session.user.role!=='admin')throw fail(403,'Administrator account required.');
    if(route==='/api/drive-backup'&&req.method==='GET')return json(res,200,drive.status());
    if(route==='/api/drive-backup'&&req.method==='POST'){drive.start();return json(res,202,drive.status());}
    if(route==='/api/devices'&&req.method==='GET')return json(res,200,{devices:store.db.prepare("SELECT device,name,kind,created,(token!='') AS active FROM sync_devices").all()});
    if(route==='/api/revoke'&&req.method==='POST'){const b=await body(req,4096);store.db.prepare("UPDATE sync_devices SET token='' WHERE device=?").run(String(b.device));broadcast();return json(res,200,{ok:true});}
    if(route==='/api/live'&&req.method==='GET')return live(req,res,()=>sessions.has(token)&&sessions.get(token).until>Date.now()&&accounts.valid(sessions.get(token).user));
    if(route==='/api/conflicts'&&req.method==='GET')return json(res,200,{conflicts:store.sync.info().conflicts});
    if(route==='/api/resolve'&&req.method==='POST'){const b=await body(req,4096);const result=store.sync.resolve(b.id,b.choice,session.user.name,{source:'Web',device:'Browser · '+req.socket.remoteAddress,account:session.user.username});broadcast();return json(res,200,result);}
    if(route==='/api/logout'&&req.method==='POST'){sessions.delete(token);res.setHeader('Set-Cookie',cookie('',0));return json(res,200,{ok:true});}
    if(route==='/api/medical-file'&&req.method==='POST'){const b=await body(req,8*1024*1024);if(b.op==='put'){store.files.put(b.file,true);return json(res,200,{ok:true});}if(!store.files.referenced(store.read()).includes(b.hash))throw fail(404,'Scan not found.');return json(res,200,store.files.get(b.hash));}
    if(route==='/api/state'&&req.method==='GET')return json(res,200,store.read());
    if(route==='/api/revision'&&req.method==='GET')return json(res,200,{revision:rev(),username:session.user.username});
    if(route==='/api/backup'&&req.method==='GET'){res.setHeader('Content-Disposition','attachment; filename="MedLedger-backup-'+new Date().toISOString().slice(0,10)+'.json"');return json(res,200,store.envelope());}
    if(route==='/api/save'&&req.method==='POST'){
     const b=await body(req);if(!['employee','medicine','restock','issue','editEmployee','editMedicine','importEmployees','importMedicines','settings',...medicalActions].includes(b.action))throw fail(400,'Unknown action.');
     if(!/^[a-f0-9-]{36}$/i.test(b.requestId||''))throw fail(400,'Missing request identifier.');
     if(!b.data||typeof b.data!=='object'||Array.isArray(b.data))throw fail(400,'Missing entry.');
     const operator=session.user.name;b.data={...b.data,operator,staff:operator};
     const device=String(b.device||'Browser').slice(0,120)+' · '+req.socket.remoteAddress;
     const result=store.save(b.action,b.data,b.requestId,{operator,source:'Web',device,account:session.user.username,role:session.user.role,samplingAuthority:true});broadcast();return json(res,200,result);
    }
    if(route==='/api/import'&&req.method==='POST'){
     const b=await body(req,500*1024*1024),current=store.read();if(b.revision!==rev())throw fail(409,'Records changed. Refresh before importing.');
     if(['employees','medicines','issues','movements'].some(k=>current[k].length))throw fail(409,'Backup import is available only on an empty server. Use the documented stopped-server recovery procedure for an existing clinic.');
     if(b.backup?.format!=='MedLedger Local'||b.backup.version!==1)throw fail(400,'Unsupported backup.');const state=validate(b.backup.state);
     if(state.syncConflicts?.length)throw fail(400,'Resolve desktop sync conflicts before migration.');delete state.syncEnabled;delete state.syncArchive;delete state.syncConflicts;validate(state);
     if(b.backup.files){if(!Array.isArray(b.backup.files))throw fail(400,'Invalid scan archive.');for(const file of b.backup.files)require('../medical-files.cjs').validateFile(file);}Object.defineProperty(state,'_backupFiles',{value:b.backup.files||[]});const result=store.restore(state);broadcast();return json(res,200,result);
    }
    throw fail(404,'Not found.');
   }
   if(req.method!=='GET'&&req.method!=='HEAD')throw fail(405,'Method not allowed.');
   if(route==='/'&&!logged){res.writeHead(302,{Location:'/login.html'});return res.end();}
   const assets={'/':'index.html','/app.js':'app.js','/app.css':'app.css','/bridge.js':'bridge.js','/login.html':'login.html','/login.js':'login.js','/login.css':'login.css'};
   const file=assets[route];if(!file)throw fail(404,'Not found.');const ext=path.extname(file),type={'.html':'text/html; charset=utf-8','.js':'text/javascript; charset=utf-8','.css':'text/css; charset=utf-8'}[ext];res.setHeader('Content-Type',type);const bytes=fs.readFileSync(path.join(directory,file));return res.end(req.method==='HEAD'?undefined:bytes);
  }catch(e){if(!res.headersSent)json(res,e.status||400,{error:e.message||'Request failed.'});else res.end();}
 });
 server.requestTimeout=30000;server.headersTimeout=15000;server.maxHeadersCount=50;
 const cleanup=setInterval(()=>{for(const [k,v] of sessions)if(v.until<Date.now())sessions.delete(k);},60000);cleanup.unref();
 return {server,store,accounts,drive,close:async()=>{clearInterval(cleanup);server.closeAllConnections();await new Promise(resolve=>server.close(resolve));await drive.close();store.close();}};
}
if(require.main===module){try{const app=createApp();app.server.listen(Number(process.env.PORT||8080),'0.0.0.0',()=>console.log('MedLedger web listening on port '+(process.env.PORT||8080)));for(const signal of ['SIGINT','SIGTERM'])process.on(signal,()=>app.close().then(()=>process.exit(0)));}catch(e){console.error(e.message);process.exit(1);}}
module.exports={createApp};
