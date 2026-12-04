const crypto=require('node:crypto');const {promisify}=require('node:util');const pbkdf=promisify(crypto.pbkdf2);const {AccountSession}=require('./accounts-session.cjs');
function nativeAccounts(store,central){
 store.db.exec('CREATE TABLE IF NOT EXISTS local_accounts (id INTEGER PRIMARY KEY,payload TEXT NOT NULL)');
 const session=new AccountSession({
 scope:()=>store.sync.config()?.mode==='central'?store.sync.config().group:null,
 load:()=>{const r=store.db.prepare('SELECT payload FROM local_accounts WHERE id=1').get();return r?JSON.parse(r.payload):{};},
 save:d=>store.db.prepare('INSERT OR REPLACE INTO local_accounts VALUES(1,?)').run(JSON.stringify(d)),
 salt:()=>crypto.randomBytes(16).toString('hex'),
 derive:async(password,salt)=>{if(typeof password!=='string'||password.length>256)throw Error('Invalid password.');return (await pbkdf(password,salt,210000,32,'sha256')).toString('hex');},
 request:async(route,data)=>{if(route==='user-login'){await central.sync();if(central.info().pending)throw Error('Wait for pending entries to synchronize before online sign-in.');}const c=store.sync.config();if(c?.mode!=='central')throw Error('Pair this device first.');return central.request(c.url,'/sync/'+route,data,c.token);}
 });
 central.onAccounts=rows=>session.directory(rows);
 return session;
}
module.exports={nativeAccounts};
