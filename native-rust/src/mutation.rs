//! Atomic local write with signed event creation. Kept internal until native
//! medical validation and server compatibility tests cover every action.
use crate::{account::Account,ledger::Ledger,medical,record,replication};
use serde_json::{json,Value};
use rusqlite::params;
use uuid::Uuid;
fn id()->String{Uuid::new_v4().to_string()}
#[allow(dead_code)]
pub fn save(ledger:&mut Ledger,account:&Account,action:&str,data:&Value)->Result<(Value,Option<Value>),String>{
 ledger.db.execute_batch("BEGIN IMMEDIATE").map_err(|e|e.to_string())?;
 let result=save_locked(ledger,account,action,data);
 if result.is_ok(){ledger.db.execute_batch("COMMIT").map_err(|e|e.to_string())?;}else{let _=ledger.db.execute_batch("ROLLBACK");}
 result
}
fn save_locked(ledger:&mut Ledger,account:&Account,action:&str,data:&Value)->Result<(Value,Option<Value>),String>{
 let user=account.require()?;let operator=user["name"].as_str().ok_or("Invalid account name")?;let username=user["username"].as_str().ok_or("Invalid username")?;let role=user["role"].as_str().ok_or("Invalid role")?;
 let before=ledger.read()?;let mut receipt=None;let mut after;
 if ["medicalConfig","medicalProfile","hiringOrder","medicalLab","sampleComplete","fitnessIssue"].contains(&action){after=before.clone();let medical_record=medical::mutate(&mut after,action,data,operator,username,role)?;let employee_id=medical_record["employeeId"].as_str().unwrap_or("");let target=before["employees"].as_array().and_then(|es|es.iter().find(|e|e["id"]==employee_id)).and_then(|e|e["name"].as_str()).unwrap_or("Medical settings");let at=chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis,true);after["activity"].as_array_mut().ok_or("Missing activity records")?.insert(0,json!({"id":id(),"at":at,"action":action,"recordId":medical_record["id"],"target":target,"operator":operator,"source":if cfg!(target_os="android"){"Android"}else{"Windows"},"device":hostname::get().unwrap_or_default().to_string_lossy(),"account":username,"reason":"","changes":[]}));}
 else{let result=record::mutate(&before,action,data,operator,username,role,&hostname::get().unwrap_or_default().to_string_lossy())?;after=result.0;receipt=result.1;}
 let c=ledger.config()?.ok_or("Pair the device first.")?;if c["mode"]!="central"{return Err("Native writes require paired Docker sync.".into());}
 let group=c["group"].as_str().ok_or("Missing clinic identity")?;let device=c["device"].as_str().ok_or("Missing device identity")?;let lease=account.lease.as_deref().ok_or("Sign in online once to authorize offline entries.")?;
 let mut events=ledger.events()?;let parent_ids:std::collections::HashSet<_>=events.iter().flat_map(|e|e["parents"].as_array().into_iter().flatten().filter_map(Value::as_str)).collect();let heads:Vec<_>=events.iter().filter(|e|e["id"].as_str().is_some_and(|id|!parent_ids.contains(id))).collect();let parents:Vec<_>=heads.iter().map(|e|e["id"].clone()).collect();let n=1+heads.iter().filter_map(|e|e["n"].as_u64()).max().unwrap_or(0);
 let event=json!({"v":1,"group":group,"id":id(),"device":device,"deviceName":c["deviceName"],"n":n,"parents":parents,"at":chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis,true),"action":action,"delta":replication::diff(&before,&after),"resolved":[],"auth":lease});
 events.push(event.clone());let (converged,pending)=replication::replay(&c["base"],&events,group)?;if !pending.is_empty(){return Err("Local history is incomplete. Reconnect and retry.".into());}
 let backups=ledger.folder.join("backups");std::fs::create_dir_all(&backups).map_err(|e|e.to_string())?;let daily=backups.join(format!("daily-{}.json",chrono::Utc::now().format("%Y-%m-%d")));if !daily.exists(){ledger.backup_to(&daily)?;}
 ledger.db.execute("INSERT INTO sync_events VALUES(?1,?2)",params![event["id"].as_str().ok_or("Invalid event")?,event.to_string()]).map_err(|e|e.to_string())?;ledger.db.execute("INSERT INTO central_outbox VALUES(?1)",[event["id"].as_str().ok_or("Invalid event")?]).map_err(|e|e.to_string())?;ledger.db.execute("UPDATE ledger SET payload=?1 WHERE id=1",[converged.to_string()]).map_err(|e|e.to_string())?;Ok((converged,receipt))
}
