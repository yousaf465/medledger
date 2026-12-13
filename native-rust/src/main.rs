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
}
impl App {
    fn new(ledger:Ledger)->Result<Self,String>{Ok(Self{ledger,tab:Tab::Overview,state:Value::Null,search:String::new(),notice:String::new(),dark:true,font_scale:1.0,account:Account::new(),username:String::new(),password:String::new(),offline_login:false})}
    fn refresh(&mut self){match self.ledger.read(){Ok(state)=>self.state=state,Err(e)=>self.notice=e}}
    fn header(&mut self,ui:&mut egui::Ui){ui.horizontal(|ui|{ui.heading("MedLedger");ui.separator();ui.label("Hotel staff clinic");});ui.add_space(12.0);ui.horizontal_wrapped(|ui|{for &(tab,label) in Tab::all(){if ui.selectable_label(self.tab==tab,label).clicked(){self.tab=tab;self.search.clear();}}});ui.separator();}
    fn rows<'a>(&'a self,name:&str)->Vec<&'a Value>{let search=self.search.trim().to_lowercase();self.state.get(name).and_then(Value::as_array).map(|rows|rows.iter().filter(|row|search.is_empty()||row.to_string().to_lowercase().contains(&search)).collect()).unwrap_or_default()}
    fn login(&mut self,ui:&mut egui::Ui){ui.heading("Sign in to MedLedger");if self.ledger.config().ok().flatten().is_none(){ui.label("Connect this device to Docker before signing in. Pairing is being ported to the native app.");return;}ui.horizontal(|ui|{ui.label("Username");ui.text_edit_singleline(&mut self.username);});ui.horizontal(|ui|{ui.label("Password");ui.add(egui::TextEdit::singleline(&mut self.password).password(true));});ui.checkbox(&mut self.offline_login,"Sign in offline");if ui.button("Sign in").clicked(){match self.account.login(&self.ledger,&self.username,&self.password,self.offline_login){Ok(())=>{self.password.clear();self.refresh();self.notice.clear()},Err(e)=>self.notice=e}}}
    fn content(&mut self,ui:&mut egui::Ui){match self.tab{
        Tab::Overview=>{ui.heading("Clinic overview");let employees=self.rows("employees").len();let medicines=self.rows("medicines").len();let issues=self.rows("issues").len();ui.label(format!("{employees} employees  ·  {medicines} medicine batches  ·  {issues} dispensing slips"));},
        Tab::Employees=>{ui.heading("Employees");ui.text_edit_singleline(&mut self.search);egui::ScrollArea::vertical().show(ui,|ui|{for e in self.rows("employees"){ui.horizontal(|ui|{ui.label(e["clock"].as_str().unwrap_or(""));ui.label(RichText::new(e["name"].as_str().unwrap_or("")).strong());ui.label(e["department"].as_str().unwrap_or(""));});ui.separator();}});},
        Tab::Inventory=>{ui.heading("Medicine inventory");ui.text_edit_singleline(&mut self.search);egui::ScrollArea::vertical().show(ui,|ui|{for m in self.rows("medicines"){ui.horizontal(|ui|{ui.label(RichText::new(m["name"].as_str().unwrap_or("")).strong());ui.label(m["strength"].as_str().unwrap_or(""));ui.label(format!("Batch {} · Stock {} · Expiry {}",m["batch"].as_str().unwrap_or(""),m["stock"],m["expiry"].as_str().unwrap_or("")));});ui.separator();}});},
        Tab::Issue=>{ui.heading("Issue medicine");ui.colored_label(Color32::YELLOW,"Dispensing requires a signed-in account. The native Rust account and sync implementation is still under development.");},
        Tab::Medical=>{ui.heading("Employee medical profiles");ui.colored_label(Color32::YELLOW,"Medical data can be read in the native app. Editing and signed sync are not yet implemented.");ui.text_edit_singleline(&mut self.search);egui::ScrollArea::vertical().show(ui,|ui|{for m in self.rows("medical"){ui.label(format!("{} · {}",m["kind"].as_str().unwrap_or(""),m["employeeId"].as_str().unwrap_or("")));}});},
        Tab::Reports=>{ui.heading("Reports");ui.label("Reports are being ported to Rust.");},
        Tab::Settings=>{ui.heading("Settings");ui.checkbox(&mut self.dark,"Dark mode");ui.add(egui::Slider::new(&mut self.font_scale,0.8..=1.6).text("Font size"));if ui.button("Refresh local records").clicked(){self.refresh();}if ui.button("Export complete JSON backup").clicked(){if let Some(file)=rfd::FileDialog::new().set_file_name("MedLedger-backup.json").add_filter("MedLedger backup", &["json"]).save_file(){self.notice=match self.ledger.backup_to(&file){Ok(())=>format!("Backup saved: {}",file.display()),Err(e)=>e};}}if ui.button("Sign out").clicked(){self.account.logout();self.state=Value::Null;}ui.label(format!("Local data: {}",self.ledger.folder.display()));},
    }}
}
impl eframe::App for App {
 fn update(&mut self,ctx:&egui::Context,_frame:&mut eframe::Frame){ctx.set_visuals(if self.dark{egui::Visuals::dark()}else{egui::Visuals::light()});ctx.set_pixels_per_point(self.font_scale);egui::CentralPanel::default().show(ctx,|ui|{if !self.notice.is_empty(){ui.colored_label(Color32::YELLOW,&self.notice);}if self.account.user().is_none(){self.login(ui)}else{self.header(ui);self.content(ui);}});}
}
fn main()->eframe::Result {
 let data=std::env::var_os("APPDATA").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir).join("MedLedger Local").join("data");
 let ledger=Ledger::open(&data).expect("Cannot open clinic records");
 let app=App::new(ledger).expect("Cannot read clinic records");
 eframe::run_native("MedLedger",eframe::NativeOptions::default(),Box::new(|_|Ok(Box::new(app))))
}
