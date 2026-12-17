//! Compatibility implementation of core MedLedger record mutations.
//! Native GUI writes remain disabled until signed replication and medical actions are complete.
use serde_json::{json, Value};
use uuid::Uuid;
fn id()->String{Uuid::new_v4().to_string()}
fn now()->String{chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis,true)}
fn text(v:&Value)->String{v.as_str().unwrap_or("").trim().chars().take(300).collect()}
fn quantity(v:&Value)->Result<i64,String>{let q=v.as_i64().or_else(||v.as_str().and_then(|s|s.parse().ok())).ok_or("Quantity must be a positive whole number.")?;if !(1..=1_000_000).contains(&q){return Err("Quantity must be a positive whole number.".into());}Ok(q)}
fn array<'a>(state:&'a mut Value,key:&str)->Result<&'a mut Vec<Value>,String>{state.get_mut(key).and_then(Value::as_array_mut).ok_or_else(||format!("Missing {key} records"))}
fn find<'a>(state:&'a Value,key:&str,id:&str)->Option<&'a Value>{state.get(key)?.as_array()?.iter().find(|x|x["id"]==id)}
fn find_mut<'a>(state:&'a mut Value,key:&str,id:&str)->Option<&'a mut Value>{state.get_mut(key)?.as_array_mut()?.iter_mut().find(|x|x["id"]==id)}
fn number(state:&Value,receipt_id:&str)->String{if state["syncEnabled"]==true{format!("RX-{receipt_id}")}else{format!("RX-{:05}",state["issues"].as_array().map_or(0,Vec::len)+1)}}
fn valid_day(day:&str)->bool{chrono::NaiveDate::parse_from_str(day,"%Y-%m-%d").map(|x|x.format("%Y-%m-%d").to_string()==day).unwrap_or(false)}

#[allow(dead_code)]
pub fn mutate(before:&Value,action:&str,data:&Value,operator:&str,account:&str,role:&str,device:&str)->Result<(Value,Option<Value>),String>{
 let mut state=before.clone();if state["activity"].is_null(){state["activity"]=json!([]);}let record_id=id();let at=now();let mut receipt=None;let mut changes=Vec::new();
 match action{
 "employee"=>{let name=text(&data["name"]);let clock=text(&data["clock"]);let department=text(&data["department"]);if name.is_empty()||clock.is_empty(){return Err("Employee name and clock ID are required.".into());}if state["employees"].as_array().is_some_and(|rows|rows.iter().any(|e|e["clock"].as_str().unwrap_or("").eq_ignore_ascii_case(&clock))){return Err("This clock ID already exists.".into());}array(&mut state,"employees")?.push(json!({"id":record_id,"name":name,"clock":clock,"department":department}));},
 "medicine"=>{let name=text(&data["name"]);let batch=text(&data["batch"]);let expiry=text(&data["expiry"]);let unit=text(&data["unit"]);let strength=text(&data["strength"]);let stock=quantity(&data["stock"])?;let minimum=data["minimum"].as_i64().or_else(||data["minimum"].as_str().and_then(|s|s.parse().ok())).unwrap_or(-1);if name.is_empty()||batch.is_empty()||unit.is_empty()||!valid_day(&expiry)||minimum<0{return Err("Complete all medicine details.".into());}array(&mut state,"medicines")?.push(json!({"id":record_id,"name":name,"batch":batch,"expiry":expiry,"unit":unit,"strength":strength,"stock":stock,"minimum":minimum}));array(&mut state,"movements")?.insert(0,json!({"id":record_id,"at":at,"type":"Received","medicine":name,"batch":batch,"quantity":stock,"staff":operator}));},
 "restock"=>{let medicine_id=data["id"].as_str().ok_or("Medicine not found.")?;let amount=quantity(&data["quantity"])?;let staff=text(&data["staff"]);if staff.is_empty(){return Err("Staff name is required.".into());}let m=find_mut(&mut state,"medicines",medicine_id).ok_or("Medicine not found.")?;let name=m["name"].clone();let batch=m["batch"].clone();m["stock"]=json!(m["stock"].as_i64().ok_or("Invalid stock")?+amount);array(&mut state,"movements")?.insert(0,json!({"id":record_id,"at":at,"type":"Received","medicine":name,"batch":batch,"quantity":amount,"staff":staff}));},
 "issue"=>{let employee_id=data["employee"].as_str().ok_or("Select an employee and enter the dispensing staff name.")?;let employee=find(&state,"employees",employee_id).cloned().ok_or("Select an employee and enter the dispensing staff name.")?;let staff=operator.trim();if staff.is_empty(){return Err("Select an employee and enter the dispensing staff name.".into());}let requested=data["items"].as_array().ok_or("Add at least one medicine.")?;if requested.is_empty()||requested.len()>20{return Err("Add at least one medicine.".into());}let mut seen=std::collections::HashSet::new();let mut items=Vec::new();let day=(chrono::Utc::now()+chrono::Duration::hours(5)).date_naive().format("%Y-%m-%d").to_string();for item in requested {let medicine_id=item["id"].as_str().ok_or("Medicine not found.")?;if !seen.insert(medicine_id){return Err("Each batch may appear only once.".into());}let count=quantity(&item["quantity"])?;let m=find_mut(&mut state,"medicines",medicine_id).ok_or("Medicine not found.")?;if m["expiry"].as_str().unwrap_or("")<day.as_str(){return Err(format!("{} has expired.",m["name"].as_str().unwrap_or("Medicine")));}let stock=m["stock"].as_i64().ok_or("Invalid stock")?;if stock<count{return Err(format!("Insufficient stock of {}",m["name"].as_str().unwrap_or("Medicine")));}m["stock"]=json!(stock-count);let mut issued=m.clone();issued["quantity"]=json!(count);issued["instructions"]=json!(text(&item["instructions"]));items.push(issued);}
 let receipt_id=record_id.clone();let reference=number(&state,&receipt_id);let hotel=state["settings"]["hotel"].clone();let slip=json!({"id":receipt_id,"number":reference,"at":at,"employee":employee,"staff":staff,"condition":text(&data["condition"]),"items":items,"hotel":hotel});for m in &items{array(&mut state,"movements")?.insert(0,json!({"id":id(),"at":at,"type":"Dispensed","medicine":m["name"],"batch":m["batch"],"quantity":-m["quantity"].as_i64().unwrap_or(0),"staff":staff,"reference":reference}));}array(&mut state,"issues")?.insert(0,slip.clone());receipt=Some(slip);},
 "settings"=>{let hotel=text(&data["hotel"]);if hotel.is_empty(){return Err("Hotel name is required.".into());}state["settings"]=json!({"hotel":hotel,"width":if data["width"]=="58"{"58"}else{"80"}});},
 "editEmployee"|"editMedicine"=>{let key=if action=="editEmployee"{"employees"}else{"medicines"};let fields:&[&str]=if action=="editEmployee"{&["name","clock","department"]}else{&["name","strength","batch","expiry","unit","stock","minimum"]};let record_key=data["id"].as_str().ok_or("Record no longer exists.")?;let reason=data["reason"].as_str().unwrap_or("").trim();if reason.is_empty()||reason.len()>300{return Err("Enter a correction reason (up to 300 characters).".into());}let row=find_mut(&mut state,key,record_key).ok_or("Record no longer exists. Refresh the list.")?;for field in fields{if data["original"][*field]!=row[*field]{return Err("This record changed. Reopen it and check the latest values.".into());}let next=if ["stock","minimum"].contains(field){let raw=data[*field].as_str().map(str::to_owned).unwrap_or_else(||data[*field].to_string());if raw.is_empty()||!raw.bytes().all(|b|b.is_ascii_digit()){return Err("Stock and reorder level must be whole numbers.".into());}let n:i64=raw.parse().map_err(|_|"Invalid stock")?;if n>100_000_000{return Err("Stock and reorder level must be 0–100,000,000.".into());}json!(n)}else{let value=text(&data[*field]);if value.is_empty()&&!(["department","strength"].contains(field)){return Err(format!("Enter {field}."));}if *field=="expiry"&&!valid_day(&value){return Err("Enter a valid expiry date.".into());}json!(value)};if next!=row[*field]{changes.push(json!({"field":field,"before":row[*field],"after":next}));row[*field]=next;}}
  if changes.is_empty(){return Err("Change at least one field before saving.".into());}if action=="editMedicine"{let adjusted=changes.iter().find(|c|c["field"]=="stock");if let Some(change)=adjusted{let m=find(&state,"medicines",record_key).ok_or("Medicine not found")?;let name=m["name"].clone();let batch=m["batch"].clone();let delta=change["after"].as_i64().unwrap_or(0)-change["before"].as_i64().unwrap_or(0);array(&mut state,"movements")?.insert(0,json!({"id":id(),"at":at,"type":"Adjusted","medicine":name,"batch":batch,"quantity":delta,"staff":operator,"reference":reason}));}}if action=="editEmployee"{let clock=state["employees"].as_array().unwrap().iter().filter(|e|e["clock"].as_str().unwrap_or("").eq_ignore_ascii_case(data["clock"].as_str().unwrap_or(""))).count();if clock>1{return Err("This clock ID already exists.".into());}}},
 "importEmployees"=>{let imported=data["rows"].as_array().ok_or("Import 1 to 20,000 employees at a time.")?;if imported.is_empty()||imported.len()>20_000{return Err("Import 1 to 20,000 employees at a time.".into());}let mode=data["mode"].as_str().unwrap_or("");if !["skip","update"].contains(&mode){return Err("Choose how to handle existing clock IDs.".into());}let mut seen=std::collections::HashSet::new();for r in imported{let name=text(&r["name"]);let clock=text(&r["clock"]);let department=text(&r["department"]);if name.is_empty()||clock.is_empty()||!seen.insert(clock.to_lowercase()){return Err("Employee import has a missing or duplicate Clock ID.".into());}let existing=state["employees"].as_array().and_then(|rows|rows.iter().position(|e|e["clock"].as_str().is_some_and(|c|c.eq_ignore_ascii_case(&clock))));if let Some(index)=existing{if mode=="update"{state["employees"][index]["name"]=json!(name);state["employees"][index]["department"]=json!(department);}}else{array(&mut state,"employees")?.push(json!({"id":id(),"name":name,"clock":clock,"department":department}));}}},
 _=>return Err(format!("Action {action} is not yet ported to the native Rust app.")),
 }
 let target=match action{"issue"=>receipt.as_ref().map(|r|r["employee"]["name"].as_str().unwrap_or("").to_string()).unwrap_or_default(),"medicine"=>text(&data["name"]),"employee"=>text(&data["name"]),_=>String::new()};
 let activity=json!({"id":id(),"at":at,"action":action,"target":target,"operator":operator,"source":if cfg!(target_os="android"){"Android"}else{"Windows"},"device":device,"account":account,"reason":data["reason"].as_str().unwrap_or(""),"changes":changes});
 if !["admin","staff","clinician"].contains(&role){return Err("Invalid account role.".into());}
 state["activity"].as_array_mut().ok_or("Missing activity records")?.insert(0,activity);
 Ok((state,receipt))
}

#[cfg(test)]
mod tests{
 use super::*;
 fn state()->Value{json!({"employees":[],"medicines":[],"issues":[],"movements":[],"medical":[],"settings":{"hotel":"Hotel","width":"80"}})}
 #[test]
 fn issue_changes_stock_and_keeps_signed_operator(){
  let (s,_)=mutate(&state(),"employee",&json!({"name":"A","clock":"C1","department":"Kitchen"}),"Dr A","doctor","clinician","PC").unwrap();
  let (s,_)=mutate(&s,"medicine",&json!({"name":"Tablet","batch":"B1","expiry":"2099-01-01","unit":"Tab","stock":"10","minimum":"1","staff":"Dr A"}),"Dr A","doctor","clinician","PC").unwrap();
  let (out,receipt)=mutate(&s,"issue",&json!({"employee":s["employees"][0]["id"],"condition":"Sore throat","staff":"Imposter","items":[{"id":s["medicines"][0]["id"],"quantity":2}]}),"Dr A","doctor","clinician","PC").unwrap();
  let slip=receipt.unwrap();assert_eq!(slip["staff"],"Dr A");assert_eq!(slip["condition"],"Sore throat");assert_eq!(out["medicines"][0]["stock"],8);assert_eq!(out["movements"][0]["quantity"],-2);
  assert_eq!(s["medicines"][0]["stock"],10);
 }
 #[test]
 fn duplicate_or_expired_issue_never_changes_input(){
  let mut s=state();s["employees"]=json!([{"id":"e1","name":"A","clock":"1","department":""}]);s["medicines"]=json!([{"id":"m1","name":"Tablet","batch":"B","expiry":"2020-01-01","unit":"Tab","stock":10,"minimum":0}]);
  let before=s.clone();assert!(mutate(&s,"issue",&json!({"employee":"e1","items":[{"id":"m1","quantity":1}]}),"Dr A","doctor","clinician","PC").is_err());assert_eq!(s,before);
 }
 #[test]
 fn correction_requires_original_values_and_reason(){
  let mut s=state();s["employees"]=json!([{"id":"e1","name":"Alice","clock":"001","department":"Kitchen"}]);
  let original=s["employees"][0].clone();
  let data=json!({"id":"e1","original":original,"name":"Alice Smith","clock":"001","department":"Kitchen","reason":"Name spelling"});
  let (updated,_)=mutate(&s,"editEmployee",&data,"Doctor","doctor","clinician","PC").unwrap();
  assert_eq!(updated["employees"][0]["name"],"Alice Smith");
  assert_eq!(updated["activity"][0]["reason"],"Name spelling");
  assert!(mutate(&updated,"editEmployee",&data,"Doctor","doctor","clinician","PC").is_err());
  assert_eq!(s["employees"][0]["name"],"Alice");
 }
}
