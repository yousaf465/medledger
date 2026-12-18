//! Change format used by the Docker server. This module is deliberately kept
//! independent of the GUI so it can be checked against the JavaScript protocol.
use serde_json::{json,Value};
use std::collections::{HashMap,HashSet};
fn rows<'a>(s:&'a Value,key:&str)->&'a [Value]{s.get(key).and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[])}
fn fields(table:&str)->&'static [&'static str]{match table{"employees"=>&["name","clock","department"],"medicines"=>&["name","strength","batch","expiry","unit","minimum"],"settings"=>&["hotel","width"],_=>&[]}}
fn row_id(v:&Value)->Option<&str>{v["id"].as_str()}
fn uuid(v:&Value)->bool{v.as_str().is_some_and(|s|s.len()==36&&s.bytes().all(|b|b.is_ascii_hexdigit()||b==b'-'))}
pub fn diff(before:&Value,after:&Value)->Value{
 let mut add=json!({"employees":[],"medicines":[]});let mut patch=Vec::new();let mut stock=Vec::new();let mut append=json!({"issues":[],"movements":[],"activity":[],"medical":[]});
 for table in ["employees","medicines"] {let prior:HashMap<_,_>=rows(before,table).iter().filter_map(|r|Some((row_id(r)?,r))).collect();for r in rows(after,table){let id=match row_id(r){Some(id)=>id,None=>continue};if let Some(b)=prior.get(id){for field in fields(table){if b[*field]!=r[*field]{patch.push(json!({"table":table,"id":id,"field":field,"before":b[*field],"after":r[*field]}));}}if table=="medicines"&&b["stock"]!=r["stock"]{stock.push(json!({"id":id,"delta":r["stock"].as_i64().unwrap_or(0)-b["stock"].as_i64().unwrap_or(0)}));}}else{add[table].as_array_mut().unwrap().push(r.clone());}}}
 for field in fields("settings"){if before["settings"][*field]!=after["settings"][*field]{patch.push(json!({"table":"settings","id":"settings","field":field,"before":before["settings"][*field],"after":after["settings"][*field]}));}}
 for table in ["issues","movements","activity","medical"]{let prior:HashSet<_>=rows(before,table).iter().filter_map(row_id).collect();append[table]=json!(rows(after,table).iter().filter(|r|row_id(r).is_some_and(|id|!prior.contains(id))).collect::<Vec<_>>());}
 json!({"add":add,"patch":patch,"stock":stock,"append":append})
}
pub fn check_event(event:&Value,group:&str)->Result<(),String>{
 let parents=event["parents"].as_array().ok_or("Invalid sync event.")?;let unique:HashSet<_>=parents.iter().filter_map(Value::as_str).collect();
 if event["v"]!=1||event["group"]!=group||!uuid(&event["id"])||!uuid(&event["device"])||!event["n"].as_u64().is_some_and(|n|n>0)||parents.len()>128||parents.iter().any(|v|!uuid(v))||unique.len()!=parents.len()||event["deviceName"].as_str().is_none_or(|s|s.len()>160)||!event["action"].is_string()||!event["at"].is_string(){return Err("Invalid sync event.".into());}
 let delta=&event["delta"];if !delta["patch"].is_array()||!delta["stock"].is_array()||!delta["add"]["employees"].is_array()||!delta["add"]["medicines"].is_array(){return Err("Invalid sync changes.".into());}
 for table in ["issues","movements","activity"]{if !delta["append"][table].is_array(){return Err("Invalid sync history.".into());}}
 if !delta["append"]["medical"].is_null()&&!delta["append"]["medical"].is_array(){return Err("Invalid medical history.".into());}
 if !event["resolved"].as_array().is_some_and(|a|a.iter().all(|x|x.as_str().is_some_and(|s|s.len()<500))){return Err("Invalid resolved conflicts.".into());}
 for p in rows(delta,"patch"){let table=p["table"].as_str().unwrap_or("");if !fields(table).contains(&p["field"].as_str().unwrap_or(""))||!p["id"].is_string()||!p["before"].is_string()&&!p["before"].is_number()||!p["after"].is_string()&&!p["after"].is_number(){return Err("Invalid field change.".into());}}
 for p in rows(delta,"stock"){if !p["id"].is_string()||!p["delta"].as_i64().is_some_and(|n|n!=0&&n.unsigned_abs()<=200_000_000){return Err("Invalid stock change.".into());}}
 Ok(())
}
pub fn replay(base:&Value,events:&[Value],group:&str)->Result<(Value,Vec<String>),String>{
 let mut state=base.clone();state["syncEnabled"]=json!(true);for key in ["activity","medical"]{if state[key].is_null(){state[key]=json!([]);}}
 let mut ordered=events.to_vec();ordered.sort_by(|a,b|a["n"].as_u64().cmp(&b["n"].as_u64()).then_with(||a["id"].as_str().cmp(&b["id"].as_str())));
 let mut applied:HashMap<String,u64>=HashMap::new();let mut ancestors:HashMap<String,HashSet<String>>=HashMap::new();let mut writers:HashMap<String,String>=HashMap::new();let mut stock_writers:HashMap<String,Vec<(String,String)>>=HashMap::new();let mut conflicts=Vec::new();let mut pending=Vec::new();let mut resolved=HashSet::new();
 for e in ordered {check_event(&e,group)?;let eid=e["id"].as_str().unwrap().to_owned();let parents:Vec<String>=rows(&e,"parents").iter().filter_map(Value::as_str).map(str::to_owned).collect();if parents.iter().any(|p|!applied.contains_key(p)){pending.push(eid);continue;}
  let expected=1+parents.iter().map(|p|applied[p]).max().unwrap_or(0);if e["n"].as_u64()!=Some(expected){return Err("Invalid sync causal sequence.".into());}
  let mut known=HashSet::new();for p in &parents{known.insert(p.to_owned());if let Some(a)=ancestors.get(p){known.extend(a.iter().cloned());}}ancestors.insert(eid.clone(),known.clone());
  let delta=&e["delta"];
  for table in ["employees","medicines"]{for r in rows(&delta["add"],table){let id=row_id(r).ok_or("Invalid record ID")?;if rows(&state,table).iter().any(|old|row_id(old)==Some(id)){return Err("Duplicate sync record ID.".into());}state[table].as_array_mut().ok_or("Invalid state")?.push(r.clone());}}
  for p in rows(delta,"patch"){let table=p["table"].as_str().ok_or("Invalid patch")?;let id=p["id"].as_str().ok_or("Invalid patch")?;let field=p["field"].as_str().ok_or("Invalid patch")?;let row=if table=="settings"{&mut state["settings"]}else{state[table].as_array_mut().ok_or("Invalid patch table")?.iter_mut().find(|r|row_id(r)==Some(id)).ok_or("Missing changed record.")?};let key=format!("{table}:{id}:{field}");let last=writers.get(&key);if last.is_some_and(|last|!known.contains(last))&&row[field]!=p["after"]{conflicts.push(json!({"id":format!("field:{}:{}:{}",last.unwrap(),eid,key),"kind":"field","table":table,"record":id,"field":field,"current":row[field],"proposed":p["after"],"label":row["name"].as_str().unwrap_or("Clinic settings"),"device":e["deviceName"],"at":e["at"]}));}else{row[field]=p["after"].clone();writers.insert(key,eid.clone());}}
  for p in rows(delta,"stock"){let id=p["id"].as_str().ok_or("Invalid stock change")?;let m=state["medicines"].as_array_mut().ok_or("Invalid medicines")?.iter_mut().find(|r|row_id(r)==Some(id)).ok_or("Missing stock batch.")?;
   let prior=stock_writers.entry(id.to_owned()).or_default();for (old_id,old_action) in prior.iter(){if !known.contains(old_id)&&(e["action"]=="editMedicine"||old_action=="editMedicine"){conflicts.push(json!({"id":format!("count:{old_id}:{eid}:{id}"),"kind":"count","record":id,"label":format!("{} · {}",m["name"].as_str().unwrap_or(""),m["batch"].as_str().unwrap_or("")),"device":e["deviceName"],"at":e["at"],"current":"Concurrent stock count / movement","proposed":"Verify physical stock and correct Inventory before acknowledging."}));}}
   m["stock"]=json!(m["stock"].as_i64().ok_or("Invalid stock")?+p["delta"].as_i64().ok_or("Invalid stock delta")?);prior.push((eid.clone(),e["action"].as_str().unwrap_or("").to_owned()));}
  for table in ["issues","movements","activity","medical"]{let incoming=rows(&delta["append"],table);let existing:HashSet<_>=rows(&state,table).iter().filter_map(row_id).collect();if incoming.iter().filter_map(row_id).any(|id|existing.contains(id)){return Err("Duplicate history ID.".into());}for r in incoming.iter().rev(){state[table].as_array_mut().ok_or("Invalid history")?.insert(0,r.clone());}}
  for id in rows(&e,"resolved").iter().filter_map(Value::as_str){resolved.insert(id.to_owned());}applied.insert(eid,expected);
 }
 let mut conflicts:Vec<Value>=conflicts.into_iter().filter(|c|!resolved.contains(c["id"].as_str().unwrap_or(""))).collect();
 for m in rows(&state,"medicines"){if m["stock"].as_i64().unwrap_or(0)<0{conflicts.push(json!({"id":format!("shortage:{}",m["id"].as_str().unwrap_or("")),"kind":"shortage","label":format!("{} · {}",m["name"].as_str().unwrap_or(""),m["batch"].as_str().unwrap_or("")),"current":m["stock"],"proposed":"Count physical stock; correct Inventory with a reason."}));}}
 let mut clocks=HashSet::new();for e in rows(&state,"employees"){let clock=e["clock"].as_str().unwrap_or("").to_lowercase();if !clocks.insert(clock){conflicts.push(json!({"id":format!("duplicate:{}",e["id"].as_str().unwrap_or("")),"kind":"duplicate","label":format!("{} · {}",e["name"].as_str().unwrap_or(""),e["clock"].as_str().unwrap_or("")),"current":"Duplicate Clock ID","proposed":"Correct the employee Clock ID; receipts retain their original employee."}));}}
 let mut batches=HashSet::new();for m in rows(&state,"medicines"){let key=["name","strength","batch","expiry","unit"].iter().map(|k|m[*k].as_str().unwrap_or("").to_lowercase()).collect::<Vec<_>>().join("|");if m["stock"].as_i64().unwrap_or(0)>0&&!batches.insert(key){conflicts.push(json!({"id":format!("batch:{}",m["id"].as_str().unwrap_or("")),"kind":"duplicate","label":format!("{} · {}",m["name"].as_str().unwrap_or(""),m["batch"].as_str().unwrap_or("")),"current":"Two separate stock records for the same batch","proposed":"Check for duplicate opening stock. Correct quantities in Inventory with a reason."}));}}
 state["syncConflicts"]=json!(conflicts);
 Ok((state,pending))
}
#[cfg(test)]
mod tests{use super::*;#[test]fn captures_stock_and_history(){let a=json!({"employees":[],"medicines":[{"id":"m","stock":3,"name":"A","strength":"","batch":"B","expiry":"2099-01-01","unit":"Tab","minimum":0}],"settings":{"hotel":"H","width":"80"},"issues":[],"movements":[],"activity":[],"medical":[]});let mut b=a.clone();b["medicines"][0]["stock"]=json!(2);b["issues"]=json!([{"id":"r"}]);let d=diff(&a,&b);assert_eq!(d["stock"][0]["delta"],-1);assert_eq!(d["append"]["issues"][0]["id"],"r");}}

#[cfg(test)]
mod compatibility_tests {
 use super::*;
 #[test]
 fn matches_docker_replay_fixture() {
  let fixture:Value=serde_json::from_str(include_str!("../tests/replication.json")).unwrap();
  let events=fixture["events"].as_array().unwrap();
  let (actual,pending)=replay(&fixture["base"],events,fixture["group"].as_str().unwrap()).unwrap();
  assert!(pending.is_empty());
  assert_eq!(actual,fixture["expected"]);
 }
}
