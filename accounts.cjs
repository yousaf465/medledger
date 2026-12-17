const crypto=require('node:crypto');
const hash=s=>crypto.createHash('sha256').update(s).digest('hex');
const fail=(message,status=400)=>Object.assign(Error(message),{status});
const username=x=>{const v=String(x||'').trim().toLowerCase();if(!/^[a-z0-9][a-z0-9._-]{2,49}$/.test(v))throw fail('Username must be 3–50 letters, numbers, dots, underscores or hyphens.');return v;};
function passwordHash(password,salt=crypto.randomBytes(16).toString('hex')){if(typeof password!=='string'||password.length<12||password.length>256)throw fail('Use a password of 12–256 characters.');return {salt,verifier:crypto.scryptSync(password,salt,32).toString('hex')};}
function verify(password,row){if(typeof password!=='string'||password.length>256)return false;const actual=crypto.scryptSync(password,row.salt,32);return crypto.timingSafeEqual(actual,Buffer.from(row.verifier,'hex'));}
class Accounts{
 constructor(db,admin,password){this.db=db;this.sessions=new Map();db.exec('CREATE TABLE IF NOT EXISTS users (id TEXT PRIMARY KEY,username TEXT UNIQUE NOT NULL,name TEXT NOT NULL,role TEXT NOT NULL,enabled INTEGER NOT NULL,version INTEGER NOT NULL,salt TEXT NOT NULL,verifier TEXT NOT NULL); CREATE TABLE IF NOT EXISTS account_meta (id TEXT PRIMARY KEY,value TEXT NOT NULL); CREATE TABLE IF NOT EXISTS account_audit (id TEXT PRIMARY KEY,at TEXT,actor TEXT,target TEXT,action TEXT);');
 let key=db.prepare("SELECT value FROM account_meta WHERE id='leaseKey'").get();if(!key){key={value:crypto.randomBytes(32).toString('hex')};db.prepare('INSERT INTO account_meta VALUES(?,?)').run('leaseKey',key.value);}this.key=key.value;
 // The existing deployment login remains the recovery administrator.
 this.admin=username(admin);let row=this.byName(this.admin);
 if(!row){const h=passwordHash(password);db.prepare('INSERT INTO users VALUES(?,?,?,?,?,?,?,?)').run(crypto.randomUUID(),this.admin,this.admin,'admin',1,1,h.salt,h.verifier);}
 else if(!verify(password,row)||!row.enabled||row.role!=='admin'){const h=passwordHash(password);db.prepare("UPDATE users SET enabled=1,role='admin',version=version+1,salt=?,verifier=? WHERE id=?").run(h.salt,h.verifier,row.id);}
 }
 byName(name){return this.db.prepare('SELECT * FROM users WHERE username=?').get(name);}
 byId(id){return this.db.prepare('SELECT * FROM users WHERE id=?').get(id);}
 public(row){return {id:row.id,username:row.username,name:row.name,role:row.role,enabled:!!row.enabled,version:row.version};}
 list(){return this.db.prepare('SELECT * FROM users ORDER BY username').all().map(x=>this.public(x));}
 login(name,password,device='browser',group=''){let row;try{row=this.byName(username(name));}catch{}if(!row){crypto.scryptSync(String(password||'').slice(0,256),'missing-account',32);throw fail('Incorrect username or password.',401);}if(!verify(password,row)||!row.enabled)throw fail('Incorrect username or password, or account disabled.',401);
 const user=this.public(row),token=crypto.randomBytes(32).toString('base64url'),expires=Date.now()+365*86400000;
 this.sessions.set(hash(token),{id:row.id,version:row.version,device,until:Date.now()+12*3600000});this.clean();
 const payload=Buffer.from(JSON.stringify({user,device,group,issued:Date.now(),expires})).toString('base64url');
 const lease=payload+'.'+crypto.createHmac('sha256',this.key).update(payload).digest('base64url');
 return {user,token,lease,expires};
 }
 clean(){for(const [k,s] of this.sessions)if(s.until<Date.now())this.sessions.delete(k);}
 session(token,device){this.clean();const s=this.sessions.get(hash(String(token||''))),r=s&&this.byId(s.id);if(!r||!r.enabled||r.version!==s.version||(device&&s.device!==device))throw fail('Sign in online again.',401);return this.public(r);}
 valid(user){const r=user&&this.byId(user.id);return !!r&&!!r.enabled&&r.version===user.version;}
 edit(actor,input){if(actor.role!=='admin')throw fail('Administrator account required.',403);const name=String(input.name||'').trim();if(!name||name.length>120)throw fail('Enter a display name (up to 120 characters).');if(!['admin','staff','clinician'].includes(input.role))throw fail('Choose Administrator, Clinician or Staff.');
 const old=input.id?this.byId(input.id):null;if(input.id&&!old)throw fail('User not found.');
 const login=old?old.username:username(input.username),enabled=input.enabled!==false;
 if(old?.username===this.admin&&(!enabled||input.role!=='admin'||input.password))throw fail('The recovery administrator stays enabled. Change its password in Docker .env, then recreate the container.');
 if(old?.id===actor.id&&!enabled)throw fail('You cannot disable your own account.');
 const h=input.password?passwordHash(input.password):old?{salt:old.salt,verifier:old.verifier}:passwordHash('');
 const id=old?.id||crypto.randomUUID();
 try{this.db.prepare('INSERT INTO users VALUES(?,?,?,?,?,?,?,?) ON CONFLICT(id) DO UPDATE SET name=excluded.name,role=excluded.role,enabled=excluded.enabled,version=excluded.version,salt=excluded.salt,verifier=excluded.verifier').run(id,login,name,input.role,enabled?1:0,(old?.version||0)+1,h.salt,h.verifier);}catch(e){if(String(e.message).includes('UNIQUE'))throw fail('Username already exists.');throw e;}
 this.db.prepare('INSERT INTO account_audit VALUES(?,?,?,?,?)').run(crypto.randomUUID(),new Date().toISOString(),actor.username,login,old?'Updated account':'Created account');
 return this.public(this.byId(id));
 }
 checkEvent(e,device,group){if(!e.auth){if(e.delta?.append?.medical?.length)throw fail('Medical entries require a signed account.');return;} // Retain queued 2.0 events during migration; update all clients.
 const [payload,signature,...rest]=String(e.auth).split('.');if(rest.length||!payload||!signature)throw fail('Invalid account proof.');
 const expected=crypto.createHmac('sha256',this.key).update(payload).digest('base64url');if(hash(signature)!==hash(expected))throw fail('Invalid account proof.');
 let proof;try{proof=JSON.parse(Buffer.from(payload,'base64url'));}catch{throw fail('Invalid account proof.');}
 const at=Date.parse(e.at);if(proof.device!==device||proof.group!==group||at<proof.issued-300000||at>proof.expires)throw fail('Account proof does not match this event.');
 for(const r of e.delta.append.medical||[]){if(r.actor!==proof.user.name||r.account!==proof.user.username)throw fail('Medical identity does not match signed-in user.');if(['draw','drawChange'].includes(r.kind))throw fail('Sampling selections can only be changed on the server.');if(r.kind==='config'&&proof.user.role!=='admin')throw fail('Administrator account required.');if(r.kind==='fitness'&&!['admin','clinician'].includes(proof.user.role))throw fail('Clinician account required.');}
 for(const r of e.delta.append.activity)if(r.account!==proof.user.username||r.operator!==proof.user.name)throw fail('Activity identity does not match signed-in user.');
 for(const r of [...e.delta.append.issues,...e.delta.append.movements])if(r.staff!==proof.user.name)throw fail('Dispensing identity does not match signed-in user.');
 }
}
module.exports={Accounts};
