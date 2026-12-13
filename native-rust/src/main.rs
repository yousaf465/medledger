#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod ledger;
mod account;
mod record;
mod replication;
mod medical;
mod central;
mod mutation;
mod printing;
mod files;
mod medical_ui;
mod admin_ui;
mod backup;
mod reports;
mod ui_shell;
#[cfg(test)] mod integration;
use account::Account;
use eframe::egui::{self, Color32, RichText};
use ledger::Ledger;
use serde_json::Value;
use std::{sync::mpsc,time::{Duration,Instant}};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab { Overview, Register, Issue, Inventory, Employees, Medical, Sampling, Reports, Activity, Movements, Settings }
struct IssueItem { search:String, id:String, quantity:u32, instructions:String }
impl Default for IssueItem {fn default()->Self{Self{search:String::new(),id:String::new(),quantity:1,instructions:String::new()}}}
impl Tab {
    fn all() -> &'static [(Tab, &'static str)] {&[(Self::Overview,"Overview"),(Self::Register,"Dispensing register"),(Self::Inventory,"Inventory"),(Self::Employees,"Employees"),(Self::Medical,"Medical profiles"),(Self::Sampling,"Monthly sampling"),(Self::Reports,"Reports & trends"),(Self::Activity,"Activity log"),(Self::Movements,"Stock movements"),(Self::Settings,"Settings")]}
}
struct App {
    ledger:Ledger,
    tab:Tab,
    state:Value,
    search:String,
    notice:String,
    dark:bool,
    font_scale:f32,
    font_choice:String,
    appearance_applied:String,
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
    issue_employee:String,
    issue_query:String,
    issue_items:Vec<IssueItem>,
    receipt:Option<Value>,
    printer_name:String,
    employee_name:String,employee_clock:String,employee_department:String,
    medicine_name:String,medicine_strength:String,medicine_batch:String,medicine_expiry:String,medicine_unit:String,medicine_stock:String,medicine_minimum:String,
    restock_id:String,restock_amount:String,
    edit_original:Option<Value>,edit_draft:Value,edit_reason:String,edit_kind:String,
    medical_employee:String,medical_query:String,medical_mode:String,
    medical_date:String,medical_summary:String,medical_label:String,medical_purpose:String,medical_test:String,medical_draw:String,medical_file:Option<Value>,
    medical_decision:String,medical_designation:String,medical_registration:String,medical_restrictions:String,medical_expires:String,medical_reviewed:bool,
    sample_type:String,sample_month:String,report_mode:String,
    users:Vec<Value>,user_id:String,user_username:String,user_name:String,user_role:String,user_password:String,user_enabled:bool,
}
impl App {
    fn new(ledger:Ledger)->Result<Self,String>{let appearance=ledger.appearance()?;let (tx,rx)=mpsc::channel();let folder=ledger.folder.clone();std::thread::spawn(move||{let mut last_backup=Instant::now();loop{if let Ok(mut copy)=Ledger::open(&folder){if copy.config().ok().flatten().is_some_and(|c|c["mode"]=="central"){let status=match central::exchange(&mut copy){Ok(_)=>"Server synchronized".to_string(),Err(e)=>format!("Offline: {e}")};let _=tx.send(status);}if last_backup.elapsed()>=Duration::from_secs(15*60){let _=backup::run(&copy);last_backup=Instant::now();}}std::thread::sleep(Duration::from_secs(15));}});Ok(Self{ledger,tab:Tab::Overview,state:Value::Null,search:String::new(),notice:String::new(),dark:appearance["dark"].as_bool().unwrap_or(true),font_scale:appearance["scale"].as_f64().unwrap_or(1.0).clamp(0.8,1.6) as f32,font_choice:appearance["font"].as_str().unwrap_or("Default").to_owned(),appearance_applied:String::new(),account:Account::new(),username:String::new(),password:String::new(),offline_login:false,pair_url:String::new(),pair_user:"admin".into(),pair_password:String::new(),sync_status:String::new(),sync_updates:rx,last_refresh:Instant::now(),issue_employee:String::new(),issue_query:String::new(),issue_items:vec![IssueItem::default()],receipt:None,printer_name:appearance["printer"].as_str().unwrap_or("").to_owned(),employee_name:String::new(),employee_clock:String::new(),employee_department:String::new(),medicine_name:String::new(),medicine_strength:String::new(),medicine_batch:String::new(),medicine_expiry:String::new(),medicine_unit:"Tab".into(),medicine_stock:String::new(),medicine_minimum:"0".into(),restock_id:String::new(),restock_amount:String::new(),edit_original:None,edit_draft:Value::Null,edit_reason:String::new(),edit_kind:String::new(),medical_employee:String::new(),medical_query:String::new(),medical_mode:String::new(),medical_date:(chrono::Utc::now()+chrono::Duration::hours(5)).format("%Y-%m-%d").to_string(),medical_summary:String::new(),medical_label:String::new(),medical_purpose:"other".into(),medical_test:String::new(),medical_draw:String::new(),medical_file:None,medical_decision:String::new(),medical_designation:String::new(),medical_registration:String::new(),medical_restrictions:String::new(),medical_expires:String::new(),medical_reviewed:false,sample_type:"blood".into(),sample_month:(chrono::Utc::now()+chrono::Duration::hours(5)).format("%Y-%m").to_string(),report_mode:"daily".into(),users:Vec::new(),user_id:String::new(),user_username:String::new(),user_name:String::new(),user_role:"staff".into(),user_password:String::new(),user_enabled:true})}
    fn refresh(&mut self){match self.ledger.read(){Ok(state)=>self.state=state,Err(e)=>self.notice=e}}
    fn rows<'a>(&'a self,name:&str)->Vec<&'a Value>{let search=self.search.trim().to_lowercase();self.state.get(name).and_then(Value::as_array).map(|rows|rows.iter().filter(|row|search.is_empty()||row.to_string().to_lowercase().contains(&search)).collect()).unwrap_or_default()}
    fn login(&mut self,ui:&mut egui::Ui){ui.heading("Sign in to MedLedger");if self.ledger.config().ok().flatten().is_none(){ui.label("An administrator must connect this device to the Docker clinic once.");ui.horizontal(|ui|{ui.label("Server URL");ui.text_edit_singleline(&mut self.pair_url);});ui.horizontal(|ui|{ui.label("Admin username");ui.text_edit_singleline(&mut self.pair_user);});ui.horizontal(|ui|{ui.label("Admin password");ui.add(egui::TextEdit::singleline(&mut self.pair_password).password(true));});if ui.button("Connect device").clicked(){match central::pair(&mut self.ledger,&self.pair_url,&self.pair_user,&self.pair_password){Ok(_)=>{self.pair_password.clear();self.notice="Device paired. Sign in below.".into()},Err(e)=>self.notice=e}}return;}ui.horizontal(|ui|{ui.label("Username");ui.text_edit_singleline(&mut self.username);});ui.horizontal(|ui|{ui.label("Password");ui.add(egui::TextEdit::singleline(&mut self.password).password(true));});ui.checkbox(&mut self.offline_login,"Sign in offline");if ui.button("Sign in").clicked(){match self.account.login(&self.ledger,&self.username,&self.password,self.offline_login){Ok(())=>{self.password.clear();self.refresh();self.notice.clear()},Err(e)=>self.notice=e}}}
    fn issue(&mut self,ui:&mut egui::Ui){
        ui.heading("Issue medicine");let employees=self.state["employees"].as_array().cloned().unwrap_or_default();let medicines=self.state["medicines"].as_array().cloned().unwrap_or_default();
        let operator=self.account.user().and_then(|u|u["name"].as_str()).unwrap_or("");ui.label(format!("Dispensed by: {operator}"));
        ui.horizontal(|ui|{ui.label("Clock ID or employee name");if ui.text_edit_singleline(&mut self.issue_query).changed(){if let Some(exact)=employees.iter().find(|e|e["clock"].as_str().is_some_and(|s|s.eq_ignore_ascii_case(self.issue_query.trim()))){self.issue_employee=exact["id"].as_str().unwrap_or("").into();}else{self.issue_employee.clear();}}});
        let needle=self.issue_query.trim().to_lowercase();egui::ComboBox::from_label("Employee").selected_text(employees.iter().find(|e|e["id"]==self.issue_employee).map(|e|format!("{} · {}",e["clock"].as_str().unwrap_or(""),e["name"].as_str().unwrap_or(""))).unwrap_or_else(||"Select employee".into())).show_ui(ui,|ui|{for e in employees.iter().filter(|e|needle.is_empty()||e["clock"].as_str().unwrap_or("").to_lowercase().contains(&needle)||e["name"].as_str().unwrap_or("").to_lowercase().contains(&needle)).take(50){let id=e["id"].as_str().unwrap_or("");if ui.selectable_label(self.issue_employee==id,format!("{} · {}",e["clock"].as_str().unwrap_or(""),e["name"].as_str().unwrap_or(""))).clicked(){self.issue_employee=id.into();self.issue_query=format!("{} · {}",e["clock"].as_str().unwrap_or(""),e["name"].as_str().unwrap_or(""));}}});
        ui.separator();let mut remove=None;for (index,item) in self.issue_items.iter_mut().enumerate(){ui.group(|ui|{ui.horizontal(|ui|{ui.label(format!("Medicine {}",index+1));if ui.button("Remove").clicked(){remove=Some(index);}});if ui.text_edit_singleline(&mut item.search).changed(){if let Some(exact)=medicines.iter().find(|m|m["name"].as_str().is_some_and(|s|s.eq_ignore_ascii_case(item.search.trim()))){item.id=exact["id"].as_str().unwrap_or("").into();}else{item.id.clear();}}let needle=item.search.trim().to_lowercase();egui::ComboBox::from_id_salt(("medicine",index)).selected_text(medicines.iter().find(|m|m["id"]==item.id).map(|m|format!("{} · {} · batch {}",m["name"].as_str().unwrap_or(""),m["strength"].as_str().unwrap_or(""),m["batch"].as_str().unwrap_or(""))).unwrap_or_else(||"Select medicine".into())).show_ui(ui,|ui|{for m in medicines.iter().filter(|m|needle.is_empty()||m["name"].as_str().unwrap_or("").to_lowercase().contains(&needle)).take(50){let id=m["id"].as_str().unwrap_or("");if ui.selectable_label(item.id==id,format!("{} · {} · batch {} · stock {}",m["name"].as_str().unwrap_or(""),m["strength"].as_str().unwrap_or(""),m["batch"].as_str().unwrap_or(""),m["stock"])).clicked(){item.id=id.into();item.search=m["name"].as_str().unwrap_or("").into();}}});ui.horizontal(|ui|{ui.label("Quantity");ui.add(egui::DragValue::new(&mut item.quantity).range(1..=1_000_000));ui.label("Instructions");ui.text_edit_singleline(&mut item.instructions);});});}
        if let Some(i)=remove{self.issue_items.remove(i);}if ui.button("Add medicine").clicked()&&self.issue_items.len()<20{self.issue_items.push(IssueItem::default());}
        if ui.button("Issue and save").clicked(){let data=serde_json::json!({"employee":self.issue_employee,"items":self.issue_items.iter().map(|m|serde_json::json!({"id":m.id,"quantity":m.quantity,"instructions":m.instructions})).collect::<Vec<_>>()});match mutation::save(&mut self.ledger,&self.account,"issue",&data){Ok((state,receipt))=>{self.state=state;self.receipt=receipt;self.issue_items=vec![IssueItem::default()];self.notice="Medicine issued and saved locally. Synchronizing when connected.".into();if let Err(e)=backup::run(&self.ledger){self.notice=format!("Record saved locally; Drive folder backup failed: {e}");}},Err(e)=>self.notice=e}}
        if let Some(receipt)=&self.receipt{ui.separator();ui.heading(format!("Slip {}",receipt["number"].as_str().unwrap_or("")));ui.label(format!("{} · {}",receipt["employee"]["name"].as_str().unwrap_or(""),receipt["employee"]["clock"].as_str().unwrap_or("")));for m in receipt["items"].as_array().into_iter().flatten(){ui.label(format!("{} × {}",m["name"].as_str().unwrap_or(""),m["quantity"]));}ui.label(format!("Dispensed by: {} · Signature: ______________",receipt["staff"].as_str().unwrap_or("")));if ui.button("Print on configured ESC/POS printer").clicked(){let width=self.state["settings"]["width"].as_str().unwrap_or("80").parse().unwrap_or(80);self.notice=match printing::slip(receipt,width).and_then(|bytes|printing::print_escpos(&self.printer_name,&bytes)){Ok(())=>"Slip sent to thermal printer.".into(),Err(e)=>e};}}
    }
    fn add(&mut self,action:&str,data:Value){match mutation::save(&mut self.ledger,&self.account,action,&data){Ok((state,_))=>{self.state=state;self.notice="Record saved locally. Synchronizing when connected.".into();if let Err(e)=backup::run(&self.ledger){self.notice=format!("Record saved locally; Drive folder backup failed: {e}");}},Err(e)=>self.notice=e}}
    fn edit_record(&mut self,ui:&mut egui::Ui){let Some(original)=self.edit_original.clone() else{return};let employee=self.edit_kind=="editEmployee";ui.separator();ui.heading(if employee{"Correct employee"}else{"Correct medicine batch"});let fields:&[&str]=if employee{&["name","clock","department"]}else{&["name","strength","batch","expiry","unit","stock","minimum"]};for field in fields{ui.horizontal(|ui|{ui.label(*field);let mut value=self.edit_draft[*field].as_str().map(str::to_owned).unwrap_or_else(||self.edit_draft[*field].as_i64().map(|n|n.to_string()).unwrap_or_default());if ui.text_edit_singleline(&mut value).changed(){self.edit_draft[*field]=serde_json::json!(value);}});}ui.label("Reason for correction");ui.text_edit_singleline(&mut self.edit_reason);ui.horizontal(|ui|{if ui.button("Save correction").clicked(){let mut data=self.edit_draft.clone();data["id"]=original["id"].clone();data["original"]=original;data["reason"]=serde_json::json!(self.edit_reason);let kind=self.edit_kind.clone();self.add(&kind,data);if self.notice.starts_with("Record saved"){self.edit_original=None;self.edit_reason.clear();}}if ui.button("Cancel correction").clicked(){self.edit_original=None;self.edit_reason.clear();}});}
    fn begin_edit(&mut self,kind:&str,row:&Value){self.edit_original=Some(row.clone());self.edit_draft=row.clone();self.edit_kind=kind.into();self.edit_reason.clear();}
    fn employees(&mut self,ui:&mut egui::Ui){ui.heading("Employees");ui.label("Add employee");ui.horizontal(|ui|{ui.label("Name");ui.text_edit_singleline(&mut self.employee_name);ui.label("Clock ID");ui.text_edit_singleline(&mut self.employee_clock);});ui.horizontal(|ui|{ui.label("Department");ui.text_edit_singleline(&mut self.employee_department);});if ui.button("Save employee").clicked(){let data=serde_json::json!({"name":self.employee_name,"clock":self.employee_clock,"department":self.employee_department});self.add("employee",data);if self.notice.starts_with("Record saved"){self.employee_name.clear();self.employee_clock.clear();self.employee_department.clear();}}ui.separator();ui.label("Search by partial name or clock ID");ui.text_edit_singleline(&mut self.search);let employees=self.rows("employees").into_iter().cloned().collect::<Vec<_>>();egui::ScrollArea::vertical().show(ui,|ui|{for e in employees{ui.horizontal(|ui|{ui.label(e["clock"].as_str().unwrap_or(""));ui.label(RichText::new(e["name"].as_str().unwrap_or("")).strong());ui.label(e["department"].as_str().unwrap_or(""));if ui.button("Correct").clicked(){self.begin_edit("editEmployee",&e);}});ui.separator();}});self.edit_record(ui);}
    fn inventory(&mut self,ui:&mut egui::Ui){ui.heading("Medicine inventory");ui.label("Add medicine batch");egui::Grid::new("medicine-entry").num_columns(2).show(ui,|ui|{ui.label("Name");ui.text_edit_singleline(&mut self.medicine_name);ui.end_row();ui.label("Strength");ui.text_edit_singleline(&mut self.medicine_strength);ui.end_row();ui.label("Batch");ui.text_edit_singleline(&mut self.medicine_batch);ui.end_row();ui.label("Expiry (YYYY-MM-DD)");ui.text_edit_singleline(&mut self.medicine_expiry);ui.end_row();ui.label("Unit");ui.text_edit_singleline(&mut self.medicine_unit);ui.end_row();ui.label("Opening stock");ui.text_edit_singleline(&mut self.medicine_stock);ui.end_row();ui.label("Minimum stock");ui.text_edit_singleline(&mut self.medicine_minimum);ui.end_row();});if ui.button("Save medicine").clicked(){let data=serde_json::json!({"name":self.medicine_name,"strength":self.medicine_strength,"batch":self.medicine_batch,"expiry":self.medicine_expiry,"unit":self.medicine_unit,"stock":self.medicine_stock,"minimum":self.medicine_minimum});self.add("medicine",data);if self.notice.starts_with("Record saved"){self.medicine_name.clear();self.medicine_batch.clear();self.medicine_stock.clear();}}ui.separator();ui.label("Search by partial medicine name or batch");ui.text_edit_singleline(&mut self.search);let medicines=self.rows("medicines").into_iter().cloned().collect::<Vec<_>>();egui::ScrollArea::vertical().show(ui,|ui|{for m in medicines{ui.horizontal(|ui|{ui.label(RichText::new(m["name"].as_str().unwrap_or("")).strong());ui.label(m["strength"].as_str().unwrap_or(""));ui.label(format!("Batch {} · Stock {} · Expiry {}",m["batch"].as_str().unwrap_or(""),m["stock"],m["expiry"].as_str().unwrap_or("")));if ui.button("Restock").clicked(){self.restock_id=m["id"].as_str().unwrap_or("").into();}if ui.button("Correct").clicked(){self.begin_edit("editMedicine",&m);}});ui.separator();}});if !self.restock_id.is_empty(){ui.horizontal(|ui|{ui.label("Restock quantity");ui.text_edit_singleline(&mut self.restock_amount);if ui.button("Save restock").clicked(){let staff=self.account.user().and_then(|u|u["name"].as_str()).unwrap_or("");let data=serde_json::json!({"id":self.restock_id,"quantity":self.restock_amount,"staff":staff});self.add("restock",data);if self.notice.starts_with("Record saved"){self.restock_amount.clear();self.restock_id.clear();}}});}self.edit_record(ui);}
    fn content(&mut self,ui:&mut egui::Ui){match self.tab{
        Tab::Overview=>self.overview_screen(ui),
        Tab::Register=>self.register_screen(ui),
        Tab::Employees=>{ui_shell::card(self.dark).show(ui,|ui|self.employees(ui));},
        Tab::Inventory=>{ui_shell::card(self.dark).show(ui,|ui|self.inventory(ui));},
        Tab::Issue=>{ui_shell::card(self.dark).show(ui,|ui|self.issue(ui));},
        Tab::Medical=>{ui_shell::card(self.dark).show(ui,|ui|self.medical_screen(ui));},
        Tab::Sampling=>{ui_shell::card(self.dark).show(ui,|ui|self.medical_screen(ui));},
        Tab::Reports=>{ui_shell::card(self.dark).show(ui,|ui|{ui.heading("Dispensing reports");ui.horizontal(|ui|{for mode in ["daily","weekly","monthly"]{ui.selectable_value(&mut self.report_mode,mode.into(),mode);}});for row in reports::summary(&self.state,&self.report_mode){ui.label(format!("{} · {} slips · {} units",row.period,row.slips,row.quantity));}ui.separator();ui.heading("Medicine trends");for (name,qty) in reports::medicines(&self.state).into_iter().take(30){ui.label(format!("{name}: {qty}"));}});},
        Tab::Settings=>{ui_shell::card(self.dark).show(ui,|ui|self.settings_screen(ui));},
        Tab::Activity=>self.activity_screen(ui),
        Tab::Movements=>self.movements_screen(ui),
    }}
}
impl eframe::App for App {
 fn update(&mut self,ctx:&egui::Context,_frame:&mut eframe::Frame){ctx.set_visuals(if self.dark{egui::Visuals::dark()}else{egui::Visuals::light()});ctx.set_pixels_per_point(self.font_scale);if self.appearance_applied!=self.font_choice {let mut style=(*ctx.style()).clone();let family=if self.font_choice=="Monospace"{egui::FontFamily::Monospace}else{egui::FontFamily::Proportional};for font in style.text_styles.values_mut(){font.family=family.clone();}ctx.set_style(style);self.appearance_applied=self.font_choice.clone();}while let Ok(status)=self.sync_updates.try_recv(){self.sync_status=status;if self.account.user().is_some(){self.refresh();}}if self.last_refresh.elapsed()>Duration::from_secs(5){self.account.revalidate(&self.ledger);if self.account.user().is_some(){self.refresh();}self.last_refresh=Instant::now();}ctx.request_repaint_after(Duration::from_secs(2));if self.account.user().is_some(){self.sidebar(ctx);self.topbar(ctx);}egui::CentralPanel::default().frame(egui::Frame::new().fill(if self.dark{Color32::from_rgb(17,25,30)}else{Color32::from_rgb(246,248,246)}).inner_margin(egui::Margin::same(28))).show(ctx,|ui|{if !self.notice.is_empty(){ui.colored_label(Color32::YELLOW,&self.notice);ui.add_space(10.0);}if self.account.user().is_none(){self.login(ui)}else{self.page_heading(ui);egui::ScrollArea::vertical().show(ui,|ui|self.content(ui));}});}
}
fn main()->eframe::Result {
 let data=std::env::var_os("APPDATA").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir).join("MedLedger Native Preview").join("data");
 let ledger=Ledger::open(&data).expect("Cannot open clinic records");
 let app=App::new(ledger).expect("Cannot read clinic records");
 eframe::run_native("MedLedger",eframe::NativeOptions::default(),Box::new(|_|Ok(Box::new(app))))
}
