#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod ledger;
mod account;
mod record;
mod replication;
mod medical;
mod central;
mod mutation;
use account::Account;
use eframe::egui::{self, Color32, RichText};
use ledger::Ledger;
use serde_json::Value;
use std::{sync::mpsc,time::{Duration,Instant}};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab { Overview, Issue, Inventory, Employees, Medical, Reports, Settings }
impl Tab {
    fn all() -> &'static [(Tab, &'static str)] {&[(Self::Overview,"Overview"),(Self::Issue,"Issue medicine"),(Self::Inventory,"Inventory"),(Self::Employees,"Employees"),(Self::Medical,"Medical"),(Self::Reports,"Reports"),(Self::Settings,"Settings")]}
}
struct App {
    ledger:Ledger,
    tab:Tab,
    state:Value,
    search:String,
    notice:String,
    dark:bool,
    font_scale:f32,
    account:Account,
    username:String,
    password:String,
    offline_login:bool,
    pair_url:String,
    pair_user:String,
    pair_password:String,
    sync_status:String,
    sync_updates:mpsc::Receiver<String>,
    last_refresh:Instant,
}
impl App {
    fn new(ledger:Ledger)->Result<Self,String>{let (tx,rx)=mpsc::channel();let folder=ledger.folder.clone();std::thread::spawn(move||{loop{if let Ok(mut copy)=Ledger::open(&folder){if copy.config().ok().flatten().is_some_and(|c|c["mode"]=="central"){let status=match central::exchange(&mut copy){Ok(_)=>"Server synchronized".to_string(),Err(e)=>format!("Offline: {e}")};let _=tx.send(status);}}std::thread::sleep(Duration::from_secs(15));}});Ok(Self{ledger,tab:Tab::Overview,state:Value::Null,search:String::new(),notice:String::new(),dark:true,font_scale:1.0,account:Account::new(),username:String::new(),password:String::new(),offline_login:false,pair_url:String::new(),pair_user:"admin".into(),pair_password:String::new(),sync_status:String::new(),sync_updates:rx,last_refresh:Instant::now()})}
    fn refresh(&mut self){match self.ledger.read(){Ok(state)=>self.state=state,Err(e)=>self.notice=e}}
    fn header(&mut self,ui:&mut egui::Ui){ui.horizontal(|ui|{ui.heading("MedLedger");ui.separator();ui.label("Hotel staff clinic");});ui.add_space(12.0);ui.horizontal_wrapped(|ui|{for &(tab,label) in Tab::all(){if ui.selectable_label(self.tab==tab,label).clicked(){self.tab=tab;self.search.clear();}}});ui.separator();}
    fn rows<'a>(&'a self,name:&str)->Vec<&'a Value>{let search=self.search.trim().to_lowercase();self.state.get(name).and_then(Value::as_array).map(|rows|rows.iter().filter(|row|search.is_empty()||row.to_string().to_lowercase().contains(&search)).collect()).unwrap_or_default()}
    fn login(&mut self,ui:&mut egui::Ui){ui.heading("Sign in to MedLedger");if self.ledger.config().ok().flatten().is_none(){ui.label("An administrator must connect this device to the Docker clinic once.");ui.horizontal(|ui|{ui.label("Server URL");ui.text_edit_singleline(&mut self.pair_url);});ui.horizontal(|ui|{ui.label("Admin username");ui.text_edit_singleline(&mut self.pair_user);});ui.horizontal(|ui|{ui.label("Admin password");ui.add(egui::TextEdit::singleline(&mut self.pair_password).password(true));});if ui.button("Connect device").clicked(){match central::pair(&mut self.ledger,&self.pair_url,&self.pair_user,&self.pair_password){Ok(_)=>{self.pair_password.clear();self.notice="Device paired. Sign in below.".into()},Err(e)=>self.notice=e}}return;}ui.horizontal(|ui|{ui.label("Username");ui.text_edit_singleline(&mut self.username);});ui.horizontal(|ui|{ui.label("Password");ui.add(egui::TextEdit::singleline(&mut self.password).password(true));});ui.checkbox(&mut self.offline_login,"Sign in offline");if ui.button("Sign in").clicked(){match self.account.login(&self.ledger,&self.username,&self.password,self.offline_login){Ok(())=>{self.password.clear();self.refresh();self.notice.clear()},Err(e)=>self.notice=e}}}
    fn content(&mut self,ui:&mut egui::Ui){match self.tab{
        Tab::Overview=>{ui.heading("Clinic overview");let employees=self.rows("employees").len();let medicines=self.rows("medicines").len();let issues=self.rows("issues").len();ui.label(format!("{employees} employees  ·  {medicines} medicine batches  ·  {issues} dispensing slips"));},
        Tab::Employees=>{ui.heading("Employees");ui.text_edit_singleline(&mut self.search);egui::ScrollArea::vertical().show(ui,|ui|{for e in self.rows("employees"){ui.horizontal(|ui|{ui.label(e["clock"].as_str().unwrap_or(""));ui.label(RichText::new(e["name"].as_str().unwrap_or("")).strong());ui.label(e["department"].as_str().unwrap_or(""));});ui.separator();}});},
        Tab::Inventory=>{ui.heading("Medicine inventory");ui.text_edit_singleline(&mut self.search);egui::ScrollArea::vertical().show(ui,|ui|{for m in self.rows("medicines"){ui.horizontal(|ui|{ui.label(RichText::new(m["name"].as_str().unwrap_or("")).strong());ui.label(m["strength"].as_str().unwrap_or(""));ui.label(format!("Batch {} · Stock {} · Expiry {}",m["batch"].as_str().unwrap_or(""),m["stock"],m["expiry"].as_str().unwrap_or("")));});ui.separator();}});},
        Tab::Issue=>{ui.heading("Issue medicine");ui.colored_label(Color32::YELLOW,"Dispensing requires a signed-in account. The native Rust account and sync implementation is still under development.");},
        Tab::Medical=>{ui.heading("Employee medical profiles");ui.colored_label(Color32::YELLOW,"Medical data can be read in the native app. Editing and signed sync are not yet implemented.");ui.text_edit_singleline(&mut self.search);egui::ScrollArea::vertical().show(ui,|ui|{for m in self.rows("medical"){ui.label(format!("{} · {}",m["kind"].as_str().unwrap_or(""),m["employeeId"].as_str().unwrap_or("")));}});},
        Tab::Reports=>{ui.heading("Reports");ui.label("Reports are being ported to Rust.");},
        Tab::Settings=>{ui.heading("Settings");ui.checkbox(&mut self.dark,"Dark mode");ui.add(egui::Slider::new(&mut self.font_scale,0.8..=1.6).text("Font size"));ui.label(&self.sync_status);if ui.button("Refresh local records").clicked(){self.refresh();}if ui.button("Sync now").clicked(){self.sync_status=match central::exchange(&mut self.ledger){Ok(_)=>{self.refresh();"Server synchronized".into()},Err(e)=>format!("Offline: {e}")};}if ui.button("Export complete JSON backup").clicked(){if let Some(file)=rfd::FileDialog::new().set_file_name("MedLedger-backup.json").add_filter("MedLedger backup", &["json"]).save_file(){self.notice=match self.ledger.backup_to(&file){Ok(())=>format!("Backup saved: {}",file.display()),Err(e)=>e};}}if ui.button("Sign out").clicked(){self.account.logout();self.state=Value::Null;}ui.label(format!("Local data: {}",self.ledger.folder.display()));},
    }}
}
impl eframe::App for App {
 fn update(&mut self,ctx:&egui::Context,_frame:&mut eframe::Frame){ctx.set_visuals(if self.dark{egui::Visuals::dark()}else{egui::Visuals::light()});ctx.set_pixels_per_point(self.font_scale);while let Ok(status)=self.sync_updates.try_recv(){self.sync_status=status;if self.account.user().is_some(){self.refresh();}}if self.last_refresh.elapsed()>Duration::from_secs(5)&&self.account.user().is_some(){self.refresh();self.last_refresh=Instant::now();}ctx.request_repaint_after(Duration::from_secs(2));egui::CentralPanel::default().show(ctx,|ui|{if !self.notice.is_empty(){ui.colored_label(Color32::YELLOW,&self.notice);}if self.account.user().is_none(){self.login(ui)}else{self.header(ui);self.content(ui);}});}
}
fn main()->eframe::Result {
 let data=std::env::var_os("APPDATA").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir).join("MedLedger Local").join("data");
 let ledger=Ledger::open(&data).expect("Cannot open clinic records");
 let app=App::new(ledger).expect("Cannot read clinic records");
 eframe::run_native("MedLedger",eframe::NativeOptions::default(),Box::new(|_|Ok(Box::new(app))))
}
