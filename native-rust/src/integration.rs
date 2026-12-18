use crate::{account::Account,central,ledger::Ledger,mutation};
use serde_json::{json,Value};
use std::{process::{Child,Command,Stdio},time::{Duration,Instant}};
struct Server{child:Child,url:String}
impl Server{
 fn start(folder:std::path::PathBuf,port:u16)->Self{let repo=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();let child=Command::new("node").arg(repo.join("web/server.cjs")).env("PORT",port.to_string()).env("DATA_DIR",&folder).env("MEDLEDGER_PASSWORD","this-is-a-testing-password-123").stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();let url=format!("http://127.0.0.1:{port}");let ready=Instant::now();while ready.elapsed()<Duration::from_secs(15){if reqwest::blocking::get(format!("{url}/healthz")).is_ok_and(|r|r.status().is_success()){return Self{child,url};}std::thread::sleep(Duration::from_millis(100));}panic!("Test server did not start")}
 fn stop(&mut self){let _=self.child.kill();let _=self.child.wait();}
}
impl Drop for Server{fn drop(&mut self){self.stop();}}
#[test]
fn offline_signed_entries_rejoin_docker(){
 let port={let l=std::net::TcpListener::bind("127.0.0.1:0").unwrap();l.local_addr().unwrap().port()};let root=std::env::temp_dir().join(format!("medledger-native-sync-{}",uuid::Uuid::new_v4()));let server_dir=root.join("server");let local_dir=root.join("desktop");let mut server=Server::start(server_dir.clone(),port);let mut ledger=Ledger::open(&local_dir).unwrap();central::pair(&mut ledger,&server.url,"admin","this-is-a-testing-password-123").unwrap();let mut account=Account::new();account.login(&ledger,"admin","this-is-a-testing-password-123",false).unwrap();let (state,_)=mutation::save(&mut ledger,&account,"employee",&json!({"name":"Alice","clock":"C1","department":"Kitchen"})).unwrap();assert_eq!(state["employees"].as_array().unwrap().len(),1);central::exchange(&mut ledger).unwrap();
 server.stop();let mut offline=Account::new();offline.login(&ledger,"admin","this-is-a-testing-password-123",true).unwrap();let (state,_)=mutation::save(&mut ledger,&offline,"medicine",&json!({"name":"Tablet","batch":"B1","expiry":"2099-01-01","unit":"Tab","stock":"10","minimum":"1","strength":"500 mg"})).unwrap();let employee=state["employees"][0]["id"].clone();let medicine=state["medicines"][0]["id"].clone();let (state,slip)=mutation::save(&mut ledger,&offline,"issue",&json!({"employee":employee,"items":[{"id":medicine,"quantity":2,"instructions":"After food"}]})).unwrap();assert_eq!(slip.unwrap()["staff"],"admin");assert_eq!(state["medicines"][0]["stock"],8);
 server=Server::start(server_dir,port);central::exchange(&mut ledger).unwrap();let snapshot=central::pair(&mut ledger,&server.url,"admin","this-is-a-testing-password-123").unwrap();assert_eq!(snapshot["group"],ledger.config().unwrap().unwrap()["group"]);assert_eq!(ledger.read().unwrap()["issues"].as_array().unwrap().len(),1);drop(server);drop(ledger);let _=std::fs::remove_dir_all(root);
}
