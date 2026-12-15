//! Docker sync protocol v1, shared with Android and the previous desktop app.
//! The GUI does not call this module until differential replay validation is complete.
use crate::{account::Account,files,ledger::Ledger,replication};
use serde_json::{json,Value};
use rusqlite::{params,OptionalExtension};
use std::{collections::HashSet,time::Duration};
fn hostname()->String{hostname::get().unwrap_or_default().to_string_lossy().chars().take(160).collect()}
fn decode_response(status:reqwest::StatusCode,raw:&str)->Result<Value,String>{
 let value:Value=serde_json::from_str(raw).map_err(|_|format!("This address did not return MedLedger sync data (HTTP {}). Check the Docker server URL and published port.",status.as_u16()))?;
 if !status.is_success(){return Err(value["error"].as_str().unwrap_or("MedLedger server request failed.").into());}
 Ok(value)
}
fn request(url:&str,route:&str,data:&Value,token:Option<&str>)->Result<Value,String>{
 let client=reqwest::blocking::Client::builder().timeout(Duration::from_secs(30)).redirect(reqwest::redirect::Policy::none()).build().map_err(|e|e.to_string())?;
 let mut call=client.post(format!("{url}{route}")).header("X-MedLedger-Native","1").json(data);if let Some(token)=token{call=call.bearer_auth(token);}
 let response=call.send().map_err(|e|e.to_string())?;let status=response.status();let raw=response.text().map_err(|e|e.to_string())?;if raw.len()>100*1024*1024{return Err("Server response too large.".into());}decode_response(status,&raw)
}
fn safe_url(input:&str)->Result<String,String>{let parsed=url::Url::parse(input).map_err(|_|"Enter a server URL.")?;if !["http","https"].contains(&parsed.scheme())||!parsed.username().is_empty()||parsed.password().is_some()||parsed.query().is_some()||parsed.fragment().is_some()||parsed.path()!="/"{return Err("Enter only the server origin.".into());}let host=parsed.host_str().ok_or("Enter a server address.")?;if parsed.scheme()=="http"{
 let local=host=="localhost"||host=="127.0.0.1"||host.ends_with(".local")||host.ends_with(".lan")||host.parse::<std::net::Ipv4Addr>().is_ok_and(|ip|ip.is_private());if !local{return Err("Use HTTPS outside a private LAN.".into());}}
 Ok(parsed.origin().ascii_serialization())}
fn config(ledger:&Ledger)->Result<Value,String>{let c=ledger.config()?.ok_or("Pair the device first.")?;if c["mode"]!="central"{return Err("This clinic uses another sync mode.".into());}Ok(c)}
fn set_config(ledger:&Ledger,value:&Value)->Result<(),String>{ledger.db.execute("INSERT OR REPLACE INTO sync_config VALUES(1,?1)",[value.to_string()]).map_err(|e|e.to_string())?;Ok(())}
fn normalized(v:&Value)->Value{let mut v=v.clone();for k in ["syncEnabled","syncArchive","syncConflicts"]{v.as_object_mut().map(|o|o.remove(k));}v}
#[allow(dead_code)]
pub fn pair(ledger:&mut Ledger,url:&str,username:&str,password:&str)->Result<Value,String>{
 let url=safe_url(url)?;let old=ledger.config()?;if let Some(c)=&old{if c["mode"]=="central"&&c["url"]!=url{return Err("Keep the same server URL for an existing clinic.".into());}}
 let data=json!({"username":username,"password":password,"device":old.as_ref().and_then(|c|c["device"].as_str()),"name":hostname(),"kind":if cfg!(target_os="android"){"Android"}else{"Windows"}});let remote=request(&url,"/sync/pair",&data,None)?;
 if remote["protocol"].is_null(){return Err("This address is not a MedLedger sync server. Check the Docker server URL and published port.".into());}
 if remote["protocol"]!=1{return Err("Unsupported server sync protocol.".into());}let group=remote["group"].as_str().ok_or("Missing clinic identity")?;
 let base=&remote["base"];let events=remote["events"].as_array().ok_or("Incomplete server history")?;
 let (state,pending)=replication::replay(base,events,group)?;if !pending.is_empty(){return Err("Incomplete server snapshot.".into());}
 let before=ledger.read()?;if let Some(c)=&old{if c["mode"]=="central"&&(c["group"]!=group||remote["cursor"].as_u64()<c["cursor"].as_u64()||c["base"]!=*base){return Err("Server history moved backwards or changed. Local records are preserved.".into());}}
 else if ["employees","medicines","issues","movements"].iter().any(|k|before[*k].as_array().is_some_and(|a|!a.is_empty()))&&normalized(&before)!=normalized(&remote["state"]){return Err("Local and server records differ. Migrate a reconciled backup first.".into());}
 let backup=ledger.folder.join("backups");std::fs::create_dir_all(&backup).map_err(|e|e.to_string())?;ledger.backup_to(&backup.join(format!("before-server-pair-{}.json",chrono::Utc::now().timestamp_millis())))?;
 let c=json!({"mode":"central","group":group,"base":base,"device":remote["device"],"deviceName":hostname(),"url":url,"token":remote["token"],"cursor":remote["cursor"]});
 ledger.db.execute_batch("BEGIN IMMEDIATE").map_err(|e|e.to_string())?;
 let result=(||{if old.as_ref().is_none_or(|c|c["mode"]!="central"){ledger.db.execute_batch("DELETE FROM sync_events; DELETE FROM central_outbox;").map_err(|e|e.to_string())?;for e in events{ledger.db.execute("INSERT INTO sync_events VALUES(?1,?2)",params![e["id"].as_str().ok_or("Invalid event")?,e.to_string()]).map_err(|e|e.to_string())?;}ledger.db.execute("UPDATE ledger SET payload=?1 WHERE id=1",[state.to_string()]).map_err(|e|e.to_string())?;}set_config(ledger,&c)?;Ok::<(),String>(())})();
 if result.is_ok(){ledger.db.execute_batch("COMMIT").map_err(|e|e.to_string())?;}else{let _=ledger.db.execute_batch("ROLLBACK");}result?;Ok(c)
}
#[allow(dead_code)]
pub fn exchange(ledger:&mut Ledger)->Result<Value,String>{
 let mut c=config(ledger)?;let url=c["url"].as_str().ok_or("Missing server URL")?.to_owned();let token=c["token"].as_str().ok_or("Missing device token")?.to_owned();let group=c["group"].as_str().ok_or("Missing clinic identity")?.to_owned();
 let mut connected=false;for _ in 0..100{
  let mut query=ledger.db.prepare("SELECT e.payload FROM central_outbox o JOIN sync_events e ON e.id=o.id ORDER BY e.rowid LIMIT 200").map_err(|e|e.to_string())?;
  let outgoing:Vec<Value>=query.query_map([],|r|r.get::<_,String>(0)).map_err(|e|e.to_string())?.map(|r|serde_json::from_str(&r.map_err(|e|e.to_string())?).map_err(|e|e.to_string())).collect::<Result<_,_>>()?;drop(query);
  let response=request(&url,"/sync/exchange",&json!({"group":group,"cursor":c["cursor"].as_u64().unwrap_or(0),"events":outgoing}),Some(&token))?;
  if response["group"]!=group{return Err("Server clinic identity changed. Local records are preserved.".into());}
  let incoming=response["events"].as_array().ok_or("Invalid server exchange")?;ledger.db.execute_batch("BEGIN IMMEDIATE").map_err(|e|e.to_string())?;
  let result=(||{let mut all=ledger.events()?;let mut known:HashSet<String>=all.iter().filter_map(|e|e["id"].as_str().map(str::to_owned)).collect();let mut fresh=Vec::new();for event in incoming{replication::check_event(event,&group)?;let id=event["id"].as_str().ok_or("Invalid event")?;if known.insert(id.to_owned()){all.push(event.clone());fresh.push(event.clone());}}
   let (state,pending)=replication::replay(&c["base"],&all,&group)?;if !pending.is_empty(){return Err("Missing earlier changes. Retry synchronization.".into());}
   for e in fresh{ledger.db.execute("INSERT INTO sync_events VALUES(?1,?2)",params![e["id"].as_str().ok_or("Invalid event")?,e.to_string()]).map_err(|e|e.to_string())?;}ledger.db.execute("UPDATE ledger SET payload=?1 WHERE id=1",[state.to_string()]).map_err(|e|e.to_string())?;for id in response["ack"].as_array().ok_or("Invalid acknowledgement")?{ledger.db.execute("DELETE FROM central_outbox WHERE id=?1",[id.as_str().ok_or("Invalid acknowledgement")?]).map_err(|e|e.to_string())?;}c["cursor"]=response["cursor"].clone();set_config(ledger,&c)?;Ok::<(),String>(())})();
  if result.is_ok(){ledger.db.execute_batch("COMMIT").map_err(|e|e.to_string())?;}else{let _=ledger.db.execute_batch("ROLLBACK");}result?;if response["accounts"].is_array(){Account::reconcile_directory(ledger,&response["accounts"])?;}connected=true;
  let pending:i64=ledger.db.query_row("SELECT COUNT(*) FROM central_outbox",[],|r|r.get(0)).map_err(|e|e.to_string())?;
  if response["more"]!=true&&pending==0{break;}
 }
 let state=ledger.read()?;let mut pending_files=0;
 for hash in files::pending(ledger,&state)?{let file=files::get(ledger,&hash)?;if request(&url,"/sync/medical-file",&json!({"op":"put","file":file}),Some(&token)).is_ok(){files::mark(ledger,&hash)?;}else{pending_files+=1;}}
 for hash in files::missing(ledger,&state)?{match request(&url,"/sync/medical-file",&json!({"op":"get","hash":hash}),Some(&token)){Ok(file)=>{if files::put(ledger,&file,true).is_err(){pending_files+=1;}},Err(_)=>pending_files+=1}}
 Ok(json!({"connected":connected,"cursor":c["cursor"],"pendingFiles":pending_files}))
}
#[allow(dead_code)]
pub fn sample_draw(ledger:&mut Ledger,token:&str,kind:&str,month:&str)->Result<Value,String>{let c=config(ledger)?;let url=c["url"].as_str().ok_or("Missing server URL")?;let device_token=c["token"].as_str().ok_or("Missing device token")?;let request_id=uuid::Uuid::new_v4().to_string();let response=request(url,"/sync/sample-draw",&json!({"requestId":request_id,"data":{"type":kind,"month":month},"userToken":token}),Some(device_token))?;exchange(ledger)?;Ok(response)}
#[allow(dead_code)]
pub fn users(ledger:&Ledger,user_token:&str,input:Option<&Value>)->Result<Value,String>{let c=config(ledger)?;let url=c["url"].as_str().ok_or("Missing server URL")?;let token=c["token"].as_str().ok_or("Missing device token")?;let mut payload=input.cloned().unwrap_or(json!({}));payload["userToken"]=json!(user_token);let route=if input.is_some(){"/sync/users-edit"}else{"/sync/users-list"};request(url,route,&payload,Some(token))}

#[cfg(test)]
mod response_tests{
 use super::*;
 #[test]
 fn wrong_port_html_gives_actionable_error_without_echoing_response(){
  let message=decode_response(reqwest::StatusCode::OK,"<html>another service</html>").unwrap_err();
  assert!(message.contains("Docker server URL and published port"));
  assert!(!message.contains("another service"));
 }
 #[test]
 fn medledger_json_error_is_preserved(){
  let message=decode_response(reqwest::StatusCode::UNAUTHORIZED,r#"{"error":"Wrong administrator password."}"#).unwrap_err();
  assert_eq!(message,"Wrong administrator password.");
 }
}
