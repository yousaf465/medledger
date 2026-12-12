// Native session controller. Host provides private persistence, password derivation and network.
class AccountSession{
 constructor(host){this.host=host;this.current=null;}
 scope(){const scope=this.host.scope();if(!scope)throw Error('Connect this device to Docker first.');return scope;}
 data(){const d=this.host.load()||{};return {entries:d.entries||{},failed:d.failed||0,until:d.until||0};}
 status(){if(this.current&&this.current.expires<=Date.now())this.current=null;return {user:this.current?.user||null,offline:!!this.current?.offline,expires:this.current?.expires||0};}
 require(){const s=this.status();if(!s.user)throw Error('Sign in to continue.');return s.user;}
 proof(){this.require();return this.current.lease;}
 logout(){this.current=null;return this.status();}
 async login(input){this.logout();const scope=this.scope(),name=String(input.username||'').trim().toLowerCase(),key=scope+':'+name,d=this.data();if(d.until>Date.now())throw Error('Too many attempts. Wait one minute.');
 try{
  if(input.offline){const c=d.entries[key];if(!c||c.expires<=Date.now())throw Error('Sign in online once on this device. Offline access lasts 365 days after online sign-in.');
   if(await this.host.derive(input.password,c.salt)!==c.verifier)throw Error('Incorrect username or password.');
   this.current={...c,offline:true,token:null};
  }else{
   let r;try{r=await this.host.request('user-login',{username:name,password:input.password});}catch(e){if(e.status===401){delete d.entries[key];this.host.save(d);throw e;}if(e.status)throw e;const cached=d.entries[key];if(!cached||cached.expires<=Date.now())throw Error('Server unavailable. Sign in online to renew this device’s offline access.');if(await this.host.derive(input.password,cached.salt)!==cached.verifier)throw Error('Incorrect username or password.');this.current={...cached,offline:true,token:null};r=null;}
   if(!r){d.failed=0;d.until=0;this.host.save(d);return this.status();}
   if(!r.user||!r.lease||!r.expires)throw Error('Update the Docker server to version 2.3 first.');
   const salt=this.host.salt(),verifier=await this.host.derive(input.password,salt);
   d.entries[key]={user:r.user,lease:r.lease,expires:r.expires,salt,verifier};
   this.current={...d.entries[key],token:r.token,offline:false};
  }
  d.failed=0;d.until=0;this.host.save(d);return this.status();
 }catch(e){d.failed++;if(d.failed>=5){d.until=Date.now()+60000;d.failed=0;}this.host.save(d);throw e;}
 }
 directory(users){if(!Array.isArray(users))return;let scope;try{scope=this.scope();}catch{return;}const d=this.data();for(const [key,c] of Object.entries(d.entries)){if(!key.startsWith(scope+':'))continue;const row=users.find(u=>u.id===c.user.id);if(!row?.enabled||row.version!==c.user.version){delete d.entries[key];if(this.current?.user.id===c.user.id)this.logout();}}
 this.host.save(d);
 }
 async users(){const user=this.require();if(user.role!=='admin')throw Error('Administrator account required.');if(!this.current.token)throw Error('Sign in online to manage users.');return this.host.request('users-list',{userToken:this.current.token});}
 async edit(input){this.require();if(this.current.user.role!=='admin'||!this.current.token)throw Error('Sign in online as administrator to manage users.');const r=await this.host.request('users-edit',{...input,userToken:this.current.token});this.directory(r.users);return r;}
}
module.exports={AccountSession};
