use crate::ledger::Ledger;
use pbkdf2::pbkdf2_hmac;
use serde_json::{json, Value};
use sha2::Sha256;
use subtle::ConstantTimeEq;
use rand::RngCore;

pub struct Account {
    pub current:Option<Value>,
    pub token:Option<String>,
    pub lease:Option<String>,
    pub offline:bool,
    pub expires:i64,
}
impl Account {
    pub fn new()->Self{Self{current:None,token:None,lease:None,offline:false,expires:0}}
    pub fn logout(&mut self){self.current=None;self.token=None;self.lease=None;self.offline=false;self.expires=0;}
    pub fn user(&self)->Option<&Value>{if self.expires<=chrono::Utc::now().timestamp_millis(){None}else{self.current.as_ref()}}
    pub fn require(&self)->Result<&Value,String>{self.user().ok_or_else(||"Sign in to continue.".to_string())}
    fn cache(ledger:&Ledger)->Result<Value,String>{
        let value:Option<String>=ledger.db.query_row("SELECT payload FROM local_accounts WHERE id=1",[],|r|r.get(0)).ok();
        value.map(|s|serde_json::from_str(&s).map_err(|e|e.to_string())).unwrap_or_else(||Ok(json!({"entries":{},"failed":0,"until":0})))
    }
    fn save_cache(ledger:&Ledger,cache:&Value)->Result<(),String>{ledger.db.execute("INSERT OR REPLACE INTO local_accounts VALUES(1,?1)",[cache.to_string()]).map_err(|e|e.to_string())?;Ok(())}
    pub fn reconcile_directory(ledger:&Ledger,users:&Value)->Result<(),String>{let rows=users.as_array().ok_or("Invalid account directory")?;let group=ledger.config()?.and_then(|c|c["group"].as_str().map(str::to_owned)).ok_or("Missing clinic group")?;let mut cache=Self::cache(ledger)?;if let Some(entries)=cache["entries"].as_object_mut(){entries.retain(|key,entry|{if !key.starts_with(&format!("{group}:")){return true;}rows.iter().any(|row|row["id"]==entry["user"]["id"]&&row["enabled"]==true&&row["version"]==entry["user"]["version"])});}Self::save_cache(ledger,&cache)}
    pub fn revalidate(&mut self,ledger:&Ledger){if let Some(user)=self.current.as_ref(){let valid=(||{let group=ledger.config()?.and_then(|c|c["group"].as_str().map(str::to_owned)).ok_or("Missing clinic group")?;let name=user["username"].as_str().ok_or("Missing username")?;let cache=Self::cache(ledger)?;Ok::<bool,String>(cache["entries"][format!("{group}:{name}").as_str()]["user"]["version"]==user["version"]&&self.expires>chrono::Utc::now().timestamp_millis())})();if valid==Ok(false){self.logout();}}}
    fn verify(password:&str,entry:&Value)->Result<bool,String>{
        if password.len()>256{return Err("Invalid password.".into());}
        let salt=entry["salt"].as_str().ok_or("Invalid cached account.")?;
        let expected=hex::decode(entry["verifier"].as_str().ok_or("Invalid cached account.")?).map_err(|e|e.to_string())?;
        if expected.len()!=32{return Err("Invalid cached account.".into());}
        let mut actual=[0u8;32];pbkdf2_hmac::<Sha256>(password.as_bytes(),salt.as_bytes(),210_000,&mut actual);
        Ok(bool::from(actual.as_slice().ct_eq(expected.as_slice())))
    }
    fn cached(&mut self,entry:&Value,password:&str)->Result<(),String>{
        let expires=entry["expires"].as_i64().ok_or("Invalid cached account.")?;
        if expires<=chrono::Utc::now().timestamp_millis(){return Err("Sign in online once on this device. Offline access has expired.".into());}
        if !Self::verify(password,entry)?{return Err("Incorrect username or password.".into());}
        self.current=entry.get("user").cloned();self.lease=entry["lease"].as_str().map(str::to_owned);self.token=None;self.offline=true;self.expires=expires;Ok(())
    }
    pub fn login(&mut self,ledger:&Ledger,username:&str,password:&str,offline:bool)->Result<(),String>{
        self.logout();let config=ledger.config()?.ok_or("Connect this device to Docker first.")?;
        let group=config["group"].as_str().ok_or("Invalid clinic group")?;
        let name=username.trim().to_lowercase();let key=format!("{group}:{name}");let now=chrono::Utc::now().timestamp_millis();
        let mut cache=Self::cache(ledger)?;
        if cache["until"].as_i64().unwrap_or(0)>now{return Err("Too many attempts. Wait one minute.".into());}
        let result=(||{
            if offline{return self.cached(&cache["entries"][key.as_str()],password);}
            let url=config["url"].as_str().ok_or("Invalid server URL")?;
            let token=config["token"].as_str().ok_or("Invalid device authorization")?;
            let client=reqwest::blocking::Client::builder().timeout(std::time::Duration::from_secs(30)).build().map_err(|e|e.to_string())?;
            let response=client.post(format!("{url}/sync/user-login")).header("X-MedLedger-Native","1").bearer_auth(token).json(&json!({"username":name,"password":password})).send();
            let response=match response{Ok(r)=>r,Err(_)=>return self.cached(&cache["entries"][key.as_str()],password)};
            if response.status().as_u16()==401 {cache["entries"].as_object_mut().map(|entries|entries.remove(&key));Self::save_cache(ledger,&cache)?;return Err("Incorrect username or password, or account disabled.".into());}
            if !response.status().is_success(){return Err(format!("Server rejected sign-in: {}",response.status()));}
            let reply:Value=response.json().map_err(|e|e.to_string())?;
            let user=reply.get("user").ok_or("Update the Docker server to version 2.3 first.")?;
            let expires=reply["expires"].as_i64().ok_or("Missing offline expiry")?;
            let lease=reply["lease"].as_str().ok_or("Missing signed account lease")?;
            let mut random=[0u8;16];rand::thread_rng().fill_bytes(&mut random);let salt=hex::encode(random);
            let mut derived=[0u8;32];pbkdf2_hmac::<Sha256>(password.as_bytes(),salt.as_bytes(),210_000,&mut derived);
            let entry=json!({"user":user,"lease":lease,"expires":expires,"salt":salt,"verifier":hex::encode(derived)});
            cache["entries"][key.as_str()]=entry;self.current=Some(user.clone());self.lease=Some(lease.to_owned());self.token=reply["token"].as_str().map(str::to_owned);self.offline=false;self.expires=expires;
            Ok(())
        })();
        if result.is_ok(){cache["failed"]=json!(0);cache["until"]=json!(0)}else{let failed=cache["failed"].as_u64().unwrap_or(0)+1;cache["failed"]=json!(if failed>=5{0}else{failed});if failed>=5{cache["until"]=json!(now+60_000);}}
        Self::save_cache(ledger,&cache)?;result
    }
}
