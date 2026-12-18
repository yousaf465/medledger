#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod ledger;
use std::{collections::HashMap, io::{BufRead, BufReader, Write}, process::{Child, ChildStdin, Command, Stdio}, sync::{atomic::{AtomicU64, Ordering}, mpsc, Arc, Mutex}};
use serde_json::{json, Value};
use tauri::{Emitter, Manager};

struct Worker {
    child: Mutex<Child>,
    input: Mutex<ChildStdin>,
    pending: Arc<Mutex<HashMap<u64, mpsc::Sender<Value>>>>,
    next: AtomicU64,
    data: std::path::PathBuf,
}
impl Worker {
    fn call(&self, method: &str, args: Vec<Value>) -> Result<Value, String> {
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        let (tx, rx) = mpsc::channel();
        self.pending.lock().map_err(|e| e.to_string())?.insert(id, tx);
        let message = json!({"id":id,"method":method,"args":args}).to_string() + "\n";
        {
            let mut input = self.input.lock().map_err(|e| e.to_string())?;
            if let Err(e) = input.write_all(message.as_bytes()).and_then(|_| input.flush()) {
                self.pending.lock().map_err(|e| e.to_string())?.remove(&id);
                return Err(format!("Desktop service stopped: {e}"));
            }
        }
        rx.recv_timeout(std::time::Duration::from_secs(90)).map_err(|_| "Desktop service did not respond. Your records remain on this PC.".to_string())
    }
}
#[tauri::command]
async fn clinic_call(state: tauri::State<'_, Arc<Worker>>, method: String, mut args: Vec<Value>) -> Result<Value, String> {
    let worker = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        match method.as_str() {
            "openData" => { let allowed=worker.call("openData",vec![])?;if allowed.get("error").is_some(){return Ok(allowed);}Command::new("explorer.exe").arg(&worker.data).spawn().map_err(|e| e.to_string())?;return Ok(json!({"ok":true})); },
            "backup" => {
                args.clear();
                let file=rfd::FileDialog::new().set_title("Export clinic backup").set_file_name("MedLedger-backup.json").add_filter("MedLedger backup", &["json"]).save_file();
                args.push(file.map(|p| json!(p.to_string_lossy().to_string())).unwrap_or(Value::Null));
            },
            "restore" => {
                args.clear();
                let file=rfd::FileDialog::new().set_title("Select MedLedger backup").add_filter("MedLedger backup", &["json"]).pick_file();
                if let Some(ref p)=file {
                    let confirmed=rfd::MessageDialog::new().set_title("Restore clinic backup?").set_description("Replace records on this PC? A copy of current records will be saved first.").set_buttons(rfd::MessageButtons::YesNo).show();
                    if confirmed != rfd::MessageDialogResult::Yes {return Ok(json!({"canceled":true}));}
                    args.push(json!(p.to_string_lossy().to_string()));
                } else { args.push(Value::Null); }
            },
            "folderChoose" => {
                args.clear();
                let folder=rfd::FileDialog::new().set_title("Choose Google Drive backup folder").pick_folder();
                args.push(folder.map(|p| json!(p.to_string_lossy().to_string())).unwrap_or(Value::Null));
            },
            "syncSetup" => {
                let folder=rfd::FileDialog::new().set_title("Choose MedLedger exchange folder").pick_folder();
                args.push(folder.map(|p| json!(p.to_string_lossy().to_string())).unwrap_or(Value::Null));
            },
            _ => {}
        }
        worker.call(&method,args)
    }).await.map_err(|e| e.to_string())?
}
fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let data = std::path::PathBuf::from(std::env::var_os("APPDATA").ok_or("APPDATA is unavailable")?).join("MedLedger Local").join("data");
            std::fs::create_dir_all(&data)?;
            let (node, script) = if cfg!(debug_assertions) {
                (std::path::PathBuf::from("node"), std::path::PathBuf::from("desktop/service/worker.cjs"))
            } else {
                (app.path().resolve("runtime/node.exe", tauri::path::BaseDirectory::Resource)?, app.path().resolve("service/worker.cjs", tauri::path::BaseDirectory::Resource)?)
            };
            let mut child=Command::new(node).arg(script).arg(&data).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn()?;
            let input=child.stdin.take().ok_or("Desktop service input unavailable")?;
            let output=child.stdout.take().ok_or("Desktop service output unavailable")?;
            let pending: Arc<Mutex<HashMap<u64,mpsc::Sender<Value>>>>=Arc::new(Mutex::new(HashMap::new()));
            let reply=pending.clone();let handle=app.handle().clone();
            std::thread::spawn(move || {
                for line in BufReader::new(output).lines().flatten() {
                    if let Ok(v)=serde_json::from_str::<Value>(&line) {
                        if v.get("event").and_then(Value::as_str)==Some("changed") {let _=handle.emit("clinic:changed", ());continue;}
                        if let Some(id)=v.get("id").and_then(Value::as_u64) {
                            if let Ok(mut pending)=reply.lock() {if let Some(tx)=pending.remove(&id){let _=tx.send(v.get("value").cloned().unwrap_or(Value::Null));}}
                        }
                    }
                }
            });
            app.manage(Arc::new(Worker{child:Mutex::new(child),input:Mutex::new(input),pending,next:AtomicU64::new(1),data}));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![clinic_call])
        .build(tauri::generate_context!())
        .expect("MedLedger desktop failed to start")
        .run(|app,event| {if let tauri::RunEvent::Exit=event {if let Some(worker)=app.try_state::<Arc<Worker>>() {if let Ok(mut child)=worker.child.lock(){let _=child.kill();}}}});
}
