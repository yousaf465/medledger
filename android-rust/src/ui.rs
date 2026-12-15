use crate::{account::Account, central, ledger::Ledger, mutation, reports};
use eframe::egui::{self, Color32, RichText};
use serde_json::{json, Value};
use jni::{objects::{JObject, JString, JValue}, JavaVM};
use std::{path::PathBuf, sync::{mpsc::{self,Receiver,Sender},Mutex,OnceLock}, time::{Duration, Instant}};

static TEXT_RESULT:OnceLock<Mutex<Option<(String,String)>>> = OnceLock::new();
static REPAINT:OnceLock<egui::Context> = OnceLock::new();
static ANDROID_APP:OnceLock<winit::platform::android::activity::AndroidApp> = OnceLock::new();

#[no_mangle]
#[allow(non_snake_case)]
pub extern "system" fn Java_local_medledger_rustpreview_MainActivity_deliverText(
 mut env:jni::JNIEnv, _class:jni::objects::JClass, key:JString, value:JString
){
 if let (Ok(key),Ok(value))=(env.get_string(&key),env.get_string(&value)){
  *TEXT_RESULT.get_or_init(||Mutex::new(None)).lock().unwrap()=Some((key.into(),value.into()));
  if let Some(ctx)=REPAINT.get(){ctx.request_repaint();}
 }
}

// The palette follows ui/clinic.css, the previous Android app's visual source.
const NAVY:Color32=Color32::from_rgb(25,46,76);
const TEAL:Color32=Color32::from_rgb(18,103,88);
const PAPER:Color32=Color32::from_rgb(246,248,246);
const CARD:Color32=Color32::WHITE;
const MUTED:Color32=Color32::from_rgb(100,118,109);
const LINE:Color32=Color32::from_rgb(220,229,223);
fn accent(dark:bool)->Color32{if dark{Color32::from_rgb(131,219,192)}else{TEAL}}
fn foreground(dark:bool)->Color32{if dark{Color32::from_rgb(231,240,237)}else{Color32::from_rgb(36,60,53)}}
fn subdued(dark:bool)->Color32{if dark{Color32::from_rgb(176,195,188)}else{MUTED}}
fn surface(dark:bool)->Color32{if dark{Color32::from_rgb(27,39,46)}else{CARD}}
fn raised(dark:bool)->Color32{if dark{Color32::from_rgb(35,51,59)}else{Color32::from_rgb(240,245,241)}}
fn outline(dark:bool)->Color32{if dark{Color32::from_rgb(60,81,89)}else{LINE}}
const CONDITIONS:&[&str]=&["Abdominal pain","Acid reflux","Allergic rhinitis","Back pain","Common cold","Constipation","Cough","Diarrhoea","Dizziness","Dyspepsia","Ear pain","Fever","Food poisoning","Gastroenteritis","Headache","Hypertension","Joint pain","Menstrual pain","Migraine","Muscle pain","Nausea","Skin rash","Sore throat","Toothache","Upper respiratory infection","Urinary symptoms","Vomiting"];
#[derive(Clone,Copy,PartialEq,Eq)]
enum Page { Overview, Issue, Register, Inventory, Employees, Medical, Sampling, Reports, Activity, Movements, Settings, More }
impl Page { fn title(self)->&'static str {match self {Self::Overview=>"Overview",Self::Issue=>"Issue medicine",Self::Register=>"Dispensing register",Self::Inventory=>"Inventory",Self::Employees=>"Employees",Self::Medical=>"Medical profiles",Self::Sampling=>"Monthly sampling",Self::Reports=>"Reports & trends",Self::Activity=>"Activity log",Self::Movements=>"Stock movements",Self::Settings=>"Settings",Self::More=>"More"}} }
#[derive(Default)]struct Item { query:String,id:String,quantity:u32,instructions:String }
pub struct Clinic {
    android_app:winit::platform::android::activity::AndroidApp,
    ledger:Option<Ledger>, account:Account, state:Value, page:Page, last_page:Page, scroll_epoch:u64, message:String,
    url:String, admin:String, pair_password:String, username:String, password:String,
    search:String, employee_query:String, employee_id:String, condition:String, items:Vec<Item>, receipt:Option<Value>,
    name:String,clock:String,department:String,medicine:String,strength:String,batch:String,expiry:String,unit:String,stock:String,minimum:String,
    selected:String,amount:String,report_period:String, medical_employee:String, medical_status:String, medical_mode:String, medical_date:String, medical_summary:String, medical_label:String, medical_purpose:String, medical_test:String, medical_draw:String, medical_decision:String, medical_designation:String, medical_registration:String, medical_restrictions:String, medical_expires:String, medical_reviewed:bool, sample_type:String, sample_month:String,
    dark:bool, font_size:f32, native_scale:f32, font_choice:String, applied_font:String, last_refresh:Instant, sync_sender:Sender<String>,sync_receiver:Receiver<String>,sync_running:bool,live_started:bool,
}
impl Clinic {
 pub fn new(cc:&eframe::CreationContext<'_>,folder:PathBuf,android_app:winit::platform::android::activity::AndroidApp)->Self {
  let _=REPAINT.set(cc.egui_ctx.clone());
  let _=ANDROID_APP.set(android_app.clone());
  cc.egui_ctx.set_visuals(egui::Visuals::light());
  let (ledger,message)=match Ledger::open(folder){Ok(db)=>(Some(db),String::new()),Err(e)=>(None,e)};
  let native_scale=android_app.config().density().map(|dpi|dpi as f32/160.0).unwrap_or(1.0).clamp(1.0,4.0);
  let state=ledger.as_ref().and_then(|l|l.read().ok()).unwrap_or(Value::Null);let appearance=ledger.as_ref().and_then(|l|l.appearance().ok()).unwrap_or(Value::Null);let (sync_sender,sync_receiver)=mpsc::channel();
  Self {android_app,ledger,account:Account::new(),state,page:Page::Overview,last_page:Page::Overview,scroll_epoch:0,message,url:String::new(),admin:"admin".into(),pair_password:String::new(),username:String::new(),password:String::new(),search:String::new(),employee_query:String::new(),employee_id:String::new(),condition:String::new(),items:vec![Item{quantity:1,..Default::default()}],receipt:None,name:String::new(),clock:String::new(),department:String::new(),medicine:String::new(),strength:String::new(),batch:String::new(),expiry:String::new(),unit:"tablets".into(),stock:String::new(),minimum:"10".into(),selected:String::new(),amount:String::new(),report_period:"daily".into(),medical_employee:String::new(),medical_status:"active".into(),medical_mode:"profile".into(),medical_date:(chrono::Utc::now()+chrono::Duration::hours(5)).format("%Y-%m-%d").to_string(),medical_summary:String::new(),medical_label:String::new(),medical_purpose:"other".into(),medical_test:String::new(),medical_draw:String::new(),medical_decision:"Fit".into(),medical_designation:String::new(),medical_registration:String::new(),medical_restrictions:String::new(),medical_expires:String::new(),medical_reviewed:false,sample_type:"blood".into(),sample_month:(chrono::Utc::now()+chrono::Duration::hours(5)).format("%Y-%m").to_string(),dark:appearance["dark"].as_bool().unwrap_or(false),font_size:appearance["scale"].as_f64().unwrap_or(1.0).clamp(0.85,1.5) as f32,native_scale,font_choice:appearance["font"].as_str().unwrap_or("Roboto").into(),applied_font:String::new(),last_refresh:Instant::now(),sync_sender,sync_receiver,sync_running:false,live_started:false}
 }
 fn ledger(&self)->Option<&Ledger>{self.ledger.as_ref()}
 fn refresh(&mut self){if let Some(l)=self.ledger(){match l.read(){Ok(s)=>self.state=s,Err(e)=>self.message=e}}}
 fn save(&mut self,action:&str,data:Value){let result=match self.ledger.as_mut(){Some(l)=>mutation::save(l,&self.account,action,&data),None=>Err("Local database unavailable.".into())};match result{Ok((state,receipt))=>{self.state=state;if receipt.is_some(){self.receipt=receipt;}self.message="Saved on this device. It will sync when connected.".into();},Err(e)=>self.message=e}}
 fn sync(&mut self){if self.sync_running{return;}let Some(l)=self.ledger.as_ref() else{return};let folder=l.folder.clone();let sender=self.sync_sender.clone();self.sync_running=true;std::thread::spawn(move||{let status=match Ledger::open(folder).and_then(|mut ledger|central::exchange(&mut ledger)){Ok(_)=>"Server synchronized.".to_owned(),Err(e)=>format!("Offline: {e}")};let _=sender.send(status);});}
 fn start_live(&mut self){if self.live_started{return;}let Some(l)=self.ledger.as_ref() else{return};let Ok(Some(c))=l.config() else{return};let Some(url)=c["url"].as_str().map(str::to_owned) else{return};let Some(token)=c["token"].as_str().map(str::to_owned) else{return};self.live_started=true;let sender=self.sync_sender.clone();std::thread::spawn(move||{loop{let client=reqwest::blocking::Client::builder().timeout(Duration::from_secs(120)).build();if let Ok(client)=client{if let Ok(response)=client.get(format!("{url}/sync/live")).bearer_auth(&token).send(){if response.status().is_success(){use std::io::{BufRead,BufReader};for line in BufReader::new(response).lines(){match line{Ok(line) if line.starts_with("data:")=>{let _=sender.send("wake".into());},Ok(_)=>{},Err(_)=>break}}}}}std::thread::sleep(Duration::from_secs(5));}});}
 fn rows(&self,key:&str)->Vec<Value>{let q=self.search.trim().to_lowercase();self.state[key].as_array().into_iter().flatten().filter(|r|q.is_empty()||r.to_string().to_lowercase().contains(&q)).cloned().collect()}
 fn button(ui:&mut egui::Ui,caption:&str)->bool{
  let dark=ui.visuals().dark_mode;
  ui.add_sized([ui.available_width(),42.0],egui::Button::new(RichText::new(caption).color(if dark{Color32::from_rgb(16,45,36)}else{Color32::WHITE}).strong())
   .fill(if dark{Color32::from_rgb(135,221,193)}else{TEAL}).stroke(egui::Stroke::NONE).corner_radius(6)).clicked()
 }
 fn field(ui:&mut egui::Ui,label:&str,value:&mut String){Self::field_key(ui,label,label,value);}
 fn field_key(ui:&mut egui::Ui,key:&str,label:&str,value:&mut String){Self::field_hint(ui,key,label,value,"Tap to enter text");}
 fn field_hint(ui:&mut egui::Ui,key:&str,label:&str,value:&mut String,hint:&str){
  if let Some(lock)=TEXT_RESULT.get(){let mut result=lock.lock().unwrap();if result.as_ref().is_some_and(|(received,_)|received==key){*value=result.take().unwrap().1;}}
  let dark=ui.visuals().dark_mode;
  let secret=label.to_lowercase().contains("password");
  ui.label(RichText::new(label).color(foreground(dark)));
  ui.add_space(3.0);
  let caption=if value.is_empty(){if secret{"Tap to enter password".to_owned()}else{hint.to_owned()}}else if secret{"••••••••".to_owned()}else{value.clone()};
  let (rect,response)=ui.allocate_exact_size(egui::vec2(ui.available_width(),44.0),egui::Sense::click());
  let painter=ui.painter();
  painter.rect_filled(rect,6.0,surface(dark));
  painter.rect_stroke(rect,6.0,egui::Stroke::new(1.0,outline(dark)),egui::StrokeKind::Inside);
  painter.with_clip_rect(rect.shrink(9.0)).text(
   egui::pos2(rect.left()+12.0,rect.center().y),egui::Align2::LEFT_CENTER,caption,
   egui::FontId::proportional(13.0),if value.is_empty(){subdued(dark)}else{foreground(dark)});
  if response.on_hover_cursor(egui::CursorIcon::PointingHand).clicked(){Self::open_editor(key,value,secret);}
  ui.add_space(13.0);
 }
 fn open_editor(label:&str,value:&str,secret:bool){
  let Some(app)=ANDROID_APP.get() else{return};
  let Ok(vm)=(unsafe{JavaVM::from_raw(app.vm_as_ptr() as _)}) else{return};
  let Ok(mut env)=vm.attach_current_thread() else{return};
  let activity=unsafe{JObject::from_raw(app.activity_as_ptr() as _)};
  let result=(|| -> jni::errors::Result<()> {
   let key=env.new_string(label)?;let title=env.new_string(label)?;let current=env.new_string(value)?;
   env.call_method(&activity,"editText","(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Z)V",&[
    JValue::Object(&JObject::from(key)),JValue::Object(&JObject::from(title)),JValue::Object(&JObject::from(current)),JValue::Bool(secret as u8)])?;
   Ok(())
  })();
  std::mem::forget(activity);
  if let Err(e)=result{eprintln!("Android text editor: {e}");}
 }

 fn panel(ui:&mut egui::Ui,body:impl FnOnce(&mut egui::Ui)){
  let dark=ui.visuals().dark_mode;let width=ui.available_width();
  egui::Frame::new().fill(surface(dark)).stroke(egui::Stroke::new(1.0,outline(dark)))
   .corner_radius(9).inner_margin(16).show(ui,|ui|{ui.set_width((width-32.0).max(1.0));body(ui);});
  ui.add_space(14.0);
 }
 fn select(ui:&mut egui::Ui,id:&str,selected:&mut String,rows:&[Value],label:impl Fn(&Value)->String){
  let caption=rows.iter().find(|r|r["id"]==*selected).map(&label).unwrap_or_else(||"Select…".into());
  let limit=(ui.available_width()/7.0).max(8.0) as usize;
  let shown=if caption.chars().count()>limit{format!("{}…",caption.chars().take(limit-1).collect::<String>())}else{caption};
  egui::ComboBox::from_id_salt(id).selected_text(shown).width((ui.available_width()-22.0).max(1.0)).show_ui(ui,|ui|{
   for row in rows{let id=row["id"].as_str().unwrap_or("");ui.selectable_value(selected,id.to_owned(),label(row));}
  });ui.add_space(13.0);
 }
 fn clipboard_text(&self)->Result<String,String>{
  // AndroidApp owns the Activity global reference for the duration of this call.
  let vm=unsafe{JavaVM::from_raw(self.android_app.vm_as_ptr() as _)}.map_err(|e|e.to_string())?;
  let mut env=vm.attach_current_thread().map_err(|e|e.to_string())?;
  let activity=unsafe{JObject::from_raw(self.android_app.activity_as_ptr() as _)};
  let result=(|| -> jni::errors::Result<String> {
   let service=env.new_string("clipboard")?;
   let manager=env.call_method(&activity,"getSystemService","(Ljava/lang/String;)Ljava/lang/Object;",&[JValue::Object(&JObject::from(service))])?.l()?;
   if manager.is_null(){return Ok(String::new());}
   let clip=env.call_method(&manager,"getPrimaryClip","()Landroid/content/ClipData;",&[])?.l()?;
   if clip.is_null(){return Ok(String::new());}
   let count=env.call_method(&clip,"getItemCount","()I",&[])?.i()?;
   if count==0{return Ok(String::new());}
   let item=env.call_method(&clip,"getItemAt","(I)Landroid/content/ClipData$Item;",&[JValue::Int(0)])?.l()?;
   let chars=env.call_method(&item,"coerceToText","(Landroid/content/Context;)Ljava/lang/CharSequence;",&[JValue::Object(&activity)])?.l()?;
   let string=env.call_method(&chars,"toString","()Ljava/lang/String;",&[])?.l()?;
   Ok(env.get_string(&JString::from(string))?.into())
  })();
  std::mem::forget(activity); // JNI global reference belongs to AndroidApp.
  result.map_err(|e|e.to_string())
 }
 fn authenticate(&mut self,ui:&mut egui::Ui){
  let Some(ledger)=self.ledger() else{ui.label(&self.message);return};
  let paired=ledger.config().ok().flatten().is_some();
  ui.add_space(45.0);
  let width=ui.available_width().min(430.0);
  ui.vertical(|ui|{
   ui.set_max_width(width);
   egui::Frame::new().fill(CARD).stroke(egui::Stroke::new(1.0,LINE)).corner_radius(20).inner_margin(egui::Margin::symmetric(24,32)).show(ui,|ui|{
    ui.set_min_width((width-48.0).max(1.0));
    ui.label(RichText::new("MedLedger").size(36.0).strong().color(TEAL));
    ui.add_space(20.0);
    ui.label(RichText::new(if paired{"Hotel clinic · Sign in to your server"}else{"Hotel clinic · Connect your server"}).size(18.0).color(NAVY));
    ui.add_space(24.0);
    if !paired{
     Self::field(ui,"Docker server URL",&mut self.url);
     if ui.button("Paste server URL").clicked(){match self.clipboard_text(){Ok(text) if !text.trim().is_empty()=>self.url=text.trim().to_owned(),Ok(_)=>self.message="Clipboard is empty. Copy the server address first.".into(),Err(e)=>self.message=format!("Cannot read clipboard: {e}")}}
     ui.label(RichText::new("Example: http://192.168.18.39:8085").small().color(MUTED));
     ui.add_space(13.0);
     Self::field(ui,"Administrator username",&mut self.admin);
     Self::field(ui,"Administrator password",&mut self.pair_password);
     if ui.button("Paste administrator password").clicked(){
      match self.clipboard_text(){
       Ok(text) if !text.is_empty()=>{self.pair_password=text;self.message="Administrator password pasted.".into();},
       Ok(_)=>self.message="Clipboard is empty. Copy the password first.".into(),
       Err(_)=>self.message="Unable to read the Android clipboard.".into(),
      }
     }
     ui.add_space(20.0);
     if Self::button(ui,"Connect device"){
      if let Some(l)=self.ledger.as_mut(){self.message=match central::pair(l,&self.url,&self.admin,&self.pair_password){Ok(_)=>{self.pair_password.clear();"Device connected. Sign in below.".into()},Err(e)=>e};self.refresh();}
     }
     ui.add_space(14.0);
     ui.label(RichText::new("An administrator connects this device once. Migrate existing records before pairing.").color(MUTED));
    }else{
     Self::field(ui,"Username",&mut self.username);
     Self::field(ui,"Password",&mut self.password);
     if ui.button("Paste password").clicked(){
      match self.clipboard_text(){
       Ok(text) if !text.is_empty()=>{self.password=text;self.message="Password pasted.".into();},
       Ok(_)=>self.message="Clipboard is empty. Copy the password first.".into(),
       Err(_)=>self.message="Unable to read the Android clipboard.".into(),
      }
     }
     ui.add_space(20.0);
     if Self::button(ui,"Sign in"){
      if let Some(l)=self.ledger.as_ref(){self.message=match self.account.login(l,&self.username,&self.password,false){Ok(())=>{self.password.clear();self.refresh();String::new()},Err(e)=>e};}
     }
     if ui.button("Sign in offline").clicked(){if let Some(l)=self.ledger.as_ref(){self.message=match self.account.login(l,&self.username,&self.password,true){Ok(())=>{self.password.clear();self.refresh();String::new()},Err(e)=>e};}}
     ui.add_space(12.0);
     ui.label(RichText::new("Use the credentials configured by your clinic administrator. Local records remain available offline.").color(MUTED));
    }
   });
  });
 }
 fn overview(&mut self,ui:&mut egui::Ui){
  let medicines=self.state["medicines"].as_array().cloned().unwrap_or_default();
  let issues=self.state["issues"].as_array().cloned().unwrap_or_default();
  let today=(chrono::Utc::now()+chrono::Duration::hours(5)).format("%Y-%m-%d").to_string();
  let low=medicines.iter().filter(|m|m["stock"].as_i64().unwrap_or(0)<=m["minimum"].as_i64().unwrap_or(0)).count();
  let expired=medicines.iter().filter(|m|m["expiry"].as_str().unwrap_or("")<today.as_str()).count();
  let stats=[
   (medicines.len(),"Medicine batches","In your inventory"),
   (issues.iter().filter(|r|r["at"].as_str().unwrap_or("").starts_with(&today)).count(),"Issues today","Recorded in Pakistan time"),
   (self.state["employees"].as_array().map_or(0,Vec::len),"Registered employees","Identified by clock ID"),
   (low,"Low-stock batches",if low>0{"Ready for review"}else{"All stocked up"}),
  ];
  for pair in stats.chunks(2){ui.columns(2,|columns|{
   for (index,(value,label,note)) in pair.iter().enumerate(){Self::panel(&mut columns[index],|ui|{
    ui.label(RichText::new(*label).small().color(subdued(ui.visuals().dark_mode)));
    ui.label(RichText::new(value.to_string()).size(27.0).strong().color(foreground(ui.visuals().dark_mode)));
    ui.label(RichText::new(*note).small().color(subdued(ui.visuals().dark_mode)));
   });}
  });}
  Self::panel(ui,|ui|{
   ui.heading("Recent dispensing");ui.label(RichText::new("A record of care, one issue at a time.").small().color(subdued(ui.visuals().dark_mode)));
   ui.add_space(8.0);
   if issues.is_empty(){ui.label("No medicines issued yet");ui.label("Your dispensing records will appear here after the first issue.");}
   for r in issues.iter().take(5){ui.separator();ui.label(RichText::new(r["number"].as_str().unwrap_or("")).strong().color(accent(ui.visuals().dark_mode)));ui.label(format!("{} · {}",r["employee"]["name"].as_str().unwrap_or(""),r["staff"].as_str().unwrap_or("")));}
   if ui.button("View all dispensing records").clicked(){self.page=Page::Register;}
  });
  Self::panel(ui,|ui|{
   ui.heading("Stock watch");
   if low+expired==0{ui.label(if medicines.is_empty(){"Start with your stock"}else{"Stock looks good"});ui.label(if medicines.is_empty(){"Add medicines and opening quantities to start dispensing."}else{"No low-stock or expired batches."});}
   else{for m in medicines.iter().filter(|m|m["stock"].as_i64().unwrap_or(0)<=m["minimum"].as_i64().unwrap_or(0)||m["expiry"].as_str().unwrap_or("")<today.as_str()).take(6){ui.separator();ui.label(format!("{} · Batch {}",m["name"].as_str().unwrap_or(""),m["batch"].as_str().unwrap_or("")));ui.label(format!("{} {} remaining · Expiry {}",m["stock"],m["unit"].as_str().unwrap_or(""),m["expiry"].as_str().unwrap_or("")));}}
   if ui.button("View inventory").clicked(){self.page=Page::Inventory;}
  });
  Self::panel(ui,|ui|{ui.heading("A signed slip for every issue.");ui.label("Each issue records the dispenser’s name and a signature space on the slip.");});
 }
 fn issue(&mut self,ui:&mut egui::Ui){let employees=self.state["employees"].as_array().cloned().unwrap_or_default();let medicines=self.state["medicines"].as_array().cloned().unwrap_or_default();Self::panel(ui,|ui|{Self::field_hint(ui,"issue-employee-search","Search employees",&mut self.employee_query,"Type Clock ID or part of a name");let q=self.employee_query.trim().to_lowercase();if let Some(exact)=employees.iter().find(|r|r["clock"].as_str().is_some_and(|s|s.eq_ignore_ascii_case(&q))){self.employee_id=exact["id"].as_str().unwrap_or("").to_owned();}let options:Vec<_>=employees.iter().filter(|r|q.is_empty()||r["clock"].as_str().unwrap_or("").to_lowercase().contains(&q)||r["name"].as_str().unwrap_or("").to_lowercase().contains(&q)).cloned().collect();if !q.is_empty()&&options.len()==1{self.employee_id=options[0]["id"].as_str().unwrap_or("").to_owned();}ui.label("Employee · clock ID");Self::select(ui,"issue-employee",&mut self.employee_id,&options,|r|format!("{} · {}",r["name"].as_str().unwrap_or(""),r["clock"].as_str().unwrap_or("")));Self::field_hint(ui,"issue-condition","Disease / symptom (optional)",&mut self.condition,"Search or enter a symptom or condition");let q=self.condition.trim().to_lowercase();let mut suggestions=CONDITIONS.iter().map(|s|s.to_string()).collect::<Vec<_>>();for r in self.state["issues"].as_array().into_iter().flatten(){if let Some(name)=r["condition"].as_str(){if !name.is_empty()&&!suggestions.iter().any(|s|s.eq_ignore_ascii_case(name)){suggestions.push(name.into());}}}if !q.is_empty(){for name in suggestions.iter().filter(|s|s.to_lowercase().contains(&q)).take(6){if ui.button(name).clicked(){self.condition=name.clone();}}}ui.label(RichText::new("Choose a suggestion or enter your own.").small().color(MUTED));});
  let today=(chrono::Utc::now()+chrono::Duration::hours(5)).format("%Y-%m-%d").to_string();let available:Vec<_>=medicines.into_iter().filter(|r|r["stock"].as_i64().unwrap_or(0)>0&&r["expiry"].as_str().unwrap_or("")>=today.as_str()).collect();
  for (index,item) in self.items.iter_mut().enumerate(){Self::panel(ui,|ui|{ui.label(RichText::new(format!("Medicine {}",index+1)).strong().color(accent(ui.visuals().dark_mode)));Self::field_hint(ui,&format!("medicine-search-{index}"),"Search medicine",&mut item.query,"Type all or part of a medicine name");let q=item.query.trim().to_lowercase();let options:Vec<_>=available.iter().filter(|r|q.is_empty()||r["name"].as_str().unwrap_or("").to_lowercase().contains(&q)).cloned().collect();if options.len()==1{item.id=options[0]["id"].as_str().unwrap_or("").to_owned();}ui.label("Medicine batch");Self::select(ui,&format!("issue-medicine-{index}"),&mut item.id,&options,|r|format!("{} {} · {} · {} in stock",r["name"].as_str().unwrap_or(""),r["strength"].as_str().unwrap_or(""),r["batch"].as_str().unwrap_or(""),r["stock"]));let mut quantity=item.quantity.to_string();Self::field_key(ui,&format!("medicine-quantity-{index}"),"Quantity",&mut quantity);if let Ok(value)=quantity.parse::<u32>(){item.quantity=value.clamp(1,1_000_000);}Self::field_hint(ui,&format!("medicine-directions-{index}"),"Directions (optional)",&mut item.instructions,"As instructed by clinician");});}
  if ui.button("+ Add another medicine").clicked()&&self.items.len()<20{self.items.push(Item{quantity:1,..Default::default()});}
  if self.items.len()>1&&ui.button("Remove last medicine").clicked(){self.items.pop();}
  ui.add_space(16.0);
  let staff=self.account.user().and_then(|u|u["name"].as_str()).unwrap_or("").to_owned();
  ui.label("Dispensed by");
  let dark=ui.visuals().dark_mode;
  egui::Frame::new().fill(raised(dark)).stroke(egui::Stroke::new(1.0,outline(dark))).corner_radius(6)
   .inner_margin(egui::Margin::symmetric(12,10)).show(ui,|ui|{ui.set_width((ui.available_width()-24.0).max(1.0));ui.label(&staff);});
  ui.label(RichText::new("Selected from your signed-in account.").small().color(subdued(dark)));
  ui.add_space(15.0);
  if Self::button(ui,"Confirm & create slip"){let data=json!({"employee":self.employee_id,"condition":self.condition,"items":self.items.iter().map(|i|json!({"id":i.id,"quantity":i.quantity,"instructions":i.instructions})).collect::<Vec<_>>()});self.save("issue",data);if self.receipt.is_some(){self.items=vec![Item{quantity:1,..Default::default()}];self.condition.clear();}}
  if let Some(receipt)=&self.receipt{Self::panel(ui,|ui|{ui.heading(format!("Slip {}",receipt["number"].as_str().unwrap_or("")));ui.label(format!("{} · {}",receipt["employee"]["name"].as_str().unwrap_or(""),receipt["employee"]["clock"].as_str().unwrap_or("")));ui.label(format!("Disease / symptom: {}",receipt["condition"].as_str().unwrap_or("")));for m in receipt["items"].as_array().into_iter().flatten(){ui.label(format!("{} × {}",m["name"].as_str().unwrap_or(""),m["quantity"]));}ui.label(format!("Dispensed by: {staff}"));ui.label("Signature: ____________________");});}
 }
 fn list(&mut self,ui:&mut egui::Ui,key:&str){Self::field(ui,"Search by name, Clock ID or batch",&mut self.search);for row in self.rows(key){Self::panel(ui,|ui|{let title=if key=="employees"{format!("{} · {}",row["name"].as_str().unwrap_or(""),row["clock"].as_str().unwrap_or(""))}else if key=="medicines"{format!("{} {}",row["name"].as_str().unwrap_or(""),row["strength"].as_str().unwrap_or(""))}else{format!("{} · {}",row["number"].as_str().unwrap_or(""),row["employee"]["name"].as_str().unwrap_or(""))};ui.label(RichText::new(title).strong());if key=="medicines"{ui.label(format!("Batch {} · Stock {} · Expiry {}",row["batch"],row["stock"],row["expiry"]));if ui.button("Receive stock").clicked(){self.selected=row["id"].as_str().unwrap_or("").into();}}else if key=="employees"{ui.label(row["department"].as_str().unwrap_or(""));}else{ui.label(format!("{} · {}",row["at"].as_str().unwrap_or(""),row["staff"].as_str().unwrap_or("")));if ui.button("View slip").clicked(){self.receipt=Some(row.clone());self.page=Page::Issue;}}});}}
 fn employees(&mut self,ui:&mut egui::Ui){self.list(ui,"employees");Self::panel(ui,|ui|{ui.heading("Add employee");Self::field(ui,"Full name",&mut self.name);Self::field(ui,"Clock ID",&mut self.clock);Self::field(ui,"Department",&mut self.department);if Self::button(ui,"Save employee"){self.save("employee",json!({"name":self.name,"clock":self.clock,"department":self.department}));if self.message.starts_with("Saved"){self.name.clear();self.clock.clear();self.department.clear();}}});}
 fn inventory(&mut self,ui:&mut egui::Ui){self.list(ui,"medicines");if !self.selected.is_empty(){Self::panel(ui,|ui|{ui.heading("Receive stock");Self::field(ui,"Quantity",&mut self.amount);if Self::button(ui,"Save restock"){self.save("restock",json!({"id":self.selected,"quantity":self.amount,"staff":self.account.user().and_then(|u|u["name"].as_str()).unwrap_or("")}));if self.message.starts_with("Saved"){self.selected.clear();self.amount.clear();}}});}Self::panel(ui,|ui|{ui.heading("Add medicine batch");Self::field(ui,"Medicine name",&mut self.medicine);Self::field(ui,"Strength",&mut self.strength);Self::field(ui,"Batch",&mut self.batch);Self::field(ui,"Expiry YYYY-MM-DD",&mut self.expiry);Self::field(ui,"Unit",&mut self.unit);Self::field(ui,"Opening stock",&mut self.stock);Self::field(ui,"Low-stock threshold",&mut self.minimum);if Self::button(ui,"Save medicine"){self.save("medicine",json!({"name":self.medicine,"strength":self.strength,"batch":self.batch,"expiry":self.expiry,"unit":self.unit,"stock":self.stock,"minimum":self.minimum}));if self.message.starts_with("Saved"){self.medicine.clear();self.batch.clear();self.stock.clear();}}});}
 fn reports(&mut self,ui:&mut egui::Ui){ui.horizontal_wrapped(|ui|{for period in ["daily","weekly","monthly"]{ui.selectable_value(&mut self.report_period,period.into(),period);}});for row in reports::summary(&self.state,&self.report_period){Self::panel(ui,|ui|{ui.label(format!("{} · {} slips · {} units",row.period,row.slips,row.quantity));});}Self::panel(ui,|ui|{ui.heading("Medicine trends");for (name,n) in reports::medicines(&self.state).into_iter().take(30){ui.label(format!("{name}: {n}"));}});}
 fn medical(&mut self,ui:&mut egui::Ui){
  let employees=self.state["employees"].as_array().cloned().unwrap_or_default();let records=self.state["medical"].as_array().cloned().unwrap_or_default();
  Self::panel(ui,|ui|{ui.heading("Employee medical profile");Self::select(ui,"medical-employee",&mut self.medical_employee,&employees,|r|format!("{} · {}",r["name"].as_str().unwrap_or(""),r["clock"].as_str().unwrap_or("")));});
  if self.medical_employee.is_empty(){return;}let eid=self.medical_employee.clone();
  ui.horizontal_wrapped(|ui|{for (id,label) in [("profile","Profile"),("hiring","Hiring tests"),("lab","Lab result"),("collection","Collection"),("fitness","Fitness")]{ui.selectable_value(&mut self.medical_mode,id.into(),label);}});ui.add_space(10.0);
  let order=records.iter().find(|r|r["kind"]=="hiring"&&r["employeeId"]==eid).cloned();let mut save:Option<(&str,Value)>=None;
  Self::panel(ui,|ui|{match self.medical_mode.as_str(){
   "profile"=>{ui.heading("Profile & eligibility");egui::ComboBox::from_label("Status").selected_text(&self.medical_status).show_ui(ui,|ui|{for status in ["active","inactive"]{ui.selectable_value(&mut self.medical_status,status.into(),status);}});Self::field(ui,"Hiring date YYYY-MM-DD",&mut self.medical_date);Self::field(ui,"Notes",&mut self.medical_summary);if Self::button(ui,"Save profile"){save=Some(("medicalProfile",json!({"employeeId":eid,"status":self.medical_status,"hiredOn":self.medical_date,"notes":self.medical_summary})));}},
   "hiring"=>{ui.heading("Hiring checklist");if let Some(order)=&order{for test in order["tests"].as_array().into_iter().flatten(){ui.label(test["label"].as_str().unwrap_or(""));}}else{ui.label("CBC · LFT · RFTs · Hep B · Hep C · HIV · CXR");Self::field(ui,"Ordered on YYYY-MM-DD",&mut self.medical_date);if Self::button(ui,"Order hiring tests"){save=Some(("hiringOrder",json!({"employeeId":eid,"orderedOn":self.medical_date})));}}},
   "lab"=>{ui.heading("Record laboratory result");Self::field(ui,"Test or report label",&mut self.medical_label);Self::field(ui,"Date taken YYYY-MM-DD",&mut self.medical_date);egui::ComboBox::from_label("Purpose").selected_text(&self.medical_purpose).show_ui(ui,|ui|{for p in ["hiring","blood","handNail","urine","other"]{ui.selectable_value(&mut self.medical_purpose,p.into(),p);}});if self.medical_purpose=="hiring"{if let Some(order)=&order{egui::ComboBox::from_label("Hiring test").selected_text(&self.medical_test).show_ui(ui,|ui|{for t in order["tests"].as_array().into_iter().flatten(){ui.selectable_value(&mut self.medical_test,t["id"].as_str().unwrap_or("").into(),t["label"].as_str().unwrap_or(""));}});}else{ui.label("Order hiring tests first.");}}if ["blood","handNail","urine"].contains(&self.medical_purpose.as_str()){egui::ComboBox::from_label("Sampling list").selected_text(&self.medical_draw).show_ui(ui,|ui|{for draw in records.iter().filter(|r|r["kind"]=="draw"&&r["type"]==self.medical_purpose&&r["employees"].as_array().is_some_and(|list|list.iter().any(|e|e["id"]==eid))){ui.selectable_value(&mut self.medical_draw,draw["id"].as_str().unwrap_or("").into(),format!("{} · cycle {}",draw["month"].as_str().unwrap_or(""),draw["cycle"]));}});}Self::field(ui,"Result summary",&mut self.medical_summary);ui.label("Scanned files require Android document integration in a later preview.");if Self::button(ui,"Save result"){save=Some(("medicalLab",json!({"employeeId":eid,"label":self.medical_label,"takenOn":self.medical_date,"summary":self.medical_summary,"purpose":self.medical_purpose,"orderId":order.as_ref().and_then(|r|r["id"].as_str()).unwrap_or(""),"testId":self.medical_test,"drawId":self.medical_draw,"file":null})));}},
   "collection"=>{ui.heading("Sample collection");egui::ComboBox::from_label("Sampling list").selected_text(&self.medical_draw).show_ui(ui,|ui|{for draw in records.iter().filter(|r|r["kind"]=="draw"&&r["employees"].as_array().is_some_and(|list|list.iter().any(|e|e["id"]==eid))){ui.selectable_value(&mut self.medical_draw,draw["id"].as_str().unwrap_or("").into(),format!("{} · {}",draw["type"].as_str().unwrap_or(""),draw["month"].as_str().unwrap_or("")));}});Self::field(ui,"Collected on YYYY-MM-DD",&mut self.medical_date);Self::field(ui,"Notes",&mut self.medical_summary);if Self::button(ui,"Mark collected"){save=Some(("sampleComplete",json!({"employeeId":eid,"drawId":self.medical_draw,"collectedOn":self.medical_date,"notes":self.medical_summary})));}},
   "fitness"=>{ui.heading("Medical fitness");if let Some(order)=&order{let mut ids=Vec::new();for test in order["tests"].as_array().into_iter().flatten(){let lab=records.iter().find(|r|r["kind"]=="lab"&&r["orderId"]==order["id"]&&r["testId"]==test["id"]);ui.label(format!("{}: {}",test["label"].as_str().unwrap_or(""),lab.and_then(|r|r["summary"].as_str()).unwrap_or("MISSING")));if let Some(lab)=lab{ids.push(lab["id"].clone());}}egui::ComboBox::from_label("Decision").selected_text(&self.medical_decision).show_ui(ui,|ui|{for decision in ["Fit","Fit with restrictions","Temporarily unfit","Unfit"]{ui.selectable_value(&mut self.medical_decision,decision.into(),decision);}});Self::field(ui,"Assessment date",&mut self.medical_date);Self::field(ui,"Valid until (optional)",&mut self.medical_expires);Self::field(ui,"Designation",&mut self.medical_designation);Self::field(ui,"Registration number",&mut self.medical_registration);Self::field(ui,"Restrictions / assessment",&mut self.medical_restrictions);ui.checkbox(&mut self.medical_reviewed,"I examined the employee and reviewed the results");if Self::button(ui,"Record fitness decision"){save=Some(("fitnessIssue",json!({"employeeId":eid,"orderId":order["id"],"labIds":ids,"reviewed":self.medical_reviewed,"assessedOn":self.medical_date,"expiresOn":self.medical_expires,"decision":self.medical_decision,"restrictions":self.medical_restrictions,"designation":self.medical_designation,"registration":self.medical_registration})));}}else{ui.label("Order hiring tests first.");}},
   _=>{}
  }});if let Some((action,data))=save{self.save(action,data);}Self::panel(ui,|ui|{ui.heading("Profile history");for r in records.iter().filter(|r|r["employeeId"]==eid).take(30){ui.label(format!("{} · {}",r["kind"].as_str().unwrap_or(""),r["at"].as_str().unwrap_or("")));ui.separator();}});
 }
 fn sampling(&mut self,ui:&mut egui::Ui){Self::panel(ui,|ui|{ui.heading("Monthly sampling");ui.label("Separate no-repeat rotation for blood, hand/nail and urine drug screening.");Self::field(ui,"Month YYYY-MM",&mut self.sample_month);egui::ComboBox::from_label("Type").selected_text(&self.sample_type).show_ui(ui,|ui|{for (id,label) in [("blood","Blood"),("handNail","Hand & nail"),("urine","Urine drug screen")]{ui.selectable_value(&mut self.sample_type,id.into(),label);}});if Self::button(ui,"Draw this month's list"){let token=self.account.token.clone();self.message=match (self.ledger.as_mut(),token){(Some(ledger),Some(token))=>match central::sample_draw(ledger,&token,&self.sample_type,&self.sample_month){Ok(_)=>"Sampling list saved and synchronized.".into(),Err(e)=>e},_=>"Sign in online to draw a shared sampling list.".into()};self.refresh();}});for r in self.state["medical"].as_array().into_iter().flatten().filter(|r|r["kind"]=="draw").take(10){Self::panel(ui,|ui|{ui.label(format!("{} · {}",r["type"].as_str().unwrap_or(""),r["month"].as_str().unwrap_or("")));});}}
 fn settings(&mut self,ui:&mut egui::Ui){let before=(self.dark,self.font_size,self.font_choice.clone());Self::panel(ui,|ui|{ui.heading("Appearance");ui.checkbox(&mut self.dark,"Dark mode");ui.add(egui::Slider::new(&mut self.font_size,0.85..=1.5).text("Font size"));egui::ComboBox::from_label("Font").selected_text(&self.font_choice).show_ui(ui,|ui|{for font in ["Roboto","Noto Serif","Monospace"]{ui.selectable_value(&mut self.font_choice,font.into(),font);}});});if before!=(self.dark,self.font_size,self.font_choice.clone()){if let Some(l)=self.ledger.as_ref(){if let Err(e)=l.save_appearance(&json!({"dark":self.dark,"scale":self.font_size,"font":self.font_choice})){self.message=e;}}}Self::panel(ui,|ui|{ui.heading("Docker sync");if let Some(l)=self.ledger(){if let Ok(Some(c))=l.config(){ui.label(c["url"].as_str().unwrap_or(""));}}if Self::button(ui,"Sync now"){self.sync();}ui.label("Records remain local when disconnected.");});let conflicts=self.state["syncConflicts"].as_array().cloned().unwrap_or_default();if !conflicts.is_empty(){Self::panel(ui,|ui|{ui.heading(format!("{} sync conflicts",conflicts.len()));for c in &conflicts{ui.label(format!("{} · {}",c["kind"].as_str().unwrap_or(""),c["label"].as_str().unwrap_or("")));ui.label(format!("Current: {} · Proposed: {}",c["current"],c["proposed"]));ui.separator();}ui.label("Review and resolve on the Docker web clinic before issuing more stock.");});}Self::panel(ui,|ui|{ui.heading("Local backup");ui.label("Safety snapshots stay in the preview app's private storage. Drive export is not enabled yet.");if Self::button(ui,"Create private safety snapshot"){if let Some(l)=self.ledger(){let path=l.folder.join(format!("MedLedger-{}.json",chrono::Utc::now().format("%Y%m%d-%H%M%S")));self.message=match l.backup_to(&path){Ok(())=>format!("Backup saved: {}",path.display()),Err(e)=>e};}}});if Self::button(ui,"Sign out"){self.account.logout();}}
 fn history(&mut self,ui:&mut egui::Ui,key:&str){for row in self.rows(key){Self::panel(ui,|ui|{ui.label(format!("{} · {} · {}",row["at"].as_str().unwrap_or(""),row["action"].as_str().or_else(||row["type"].as_str()).unwrap_or(""),row["target"].as_str().or_else(||row["medicine"].as_str()).unwrap_or("")));});}}
}
impl eframe::App for Clinic {
 fn update(&mut self,ctx:&egui::Context,_frame:&mut eframe::Frame){
  let dark=self.dark&&self.account.user().is_some();
  let mut visuals=if dark{egui::Visuals::dark()}else{egui::Visuals::light()};
  visuals.override_text_color=Some(foreground(dark));
  visuals.panel_fill=surface(dark);
  visuals.widgets.inactive.bg_fill=raised(dark);
  visuals.widgets.inactive.weak_bg_fill=raised(dark);
  visuals.widgets.inactive.bg_stroke=egui::Stroke::new(1.0,outline(dark));
  visuals.widgets.inactive.fg_stroke=egui::Stroke::new(1.0,foreground(dark));
  visuals.widgets.hovered.bg_fill=raised(dark);
  visuals.widgets.hovered.fg_stroke=egui::Stroke::new(1.0,accent(dark));
  visuals.selection.bg_fill=accent(dark);
  ctx.set_visuals(visuals);
  // Keep control dimensions at the phone's density. The font-size setting only scales text.
  ctx.set_pixels_per_point(self.native_scale);
  let mut style=(*ctx.style()).clone();
  style.text_styles.insert(egui::TextStyle::Body,egui::FontId::proportional(13.0*self.font_size));
  style.text_styles.insert(egui::TextStyle::Button,egui::FontId::proportional(13.0*self.font_size));
  style.text_styles.insert(egui::TextStyle::Small,egui::FontId::proportional(11.0*self.font_size));
  style.text_styles.insert(egui::TextStyle::Heading,egui::FontId::proportional(22.0*self.font_size));
  ctx.set_style(style);
  if self.applied_font!=self.font_choice{
   let mut fonts=egui::FontDefinitions::default();
   let filename=match self.font_choice.as_str(){"Roboto"=>"Roboto-Regular.ttf","Noto Serif"=>"NotoSerif-Regular.ttf","Monospace"=>"DroidSansMono.ttf",_=>""};
   if let Ok(bytes)=std::fs::read(format!("/system/fonts/{filename}")){
    fonts.font_data.insert("android-selected".into(),egui::FontData::from_owned(bytes).into());
    fonts.families.entry(egui::FontFamily::Proportional).or_default().insert(0,"android-selected".into());
   }
   ctx.set_fonts(fonts);self.applied_font=self.font_choice.clone();
  }
  while let Ok(status)=self.sync_receiver.try_recv(){if status=="wake"{self.sync();continue;}self.message=status;self.sync_running=false;self.refresh();}
  self.start_live();
  if self.last_refresh.elapsed()>Duration::from_secs(15){
   if let Some(l)=self.ledger.as_ref(){self.account.revalidate(l);}
   if self.account.user().is_some(){self.sync();}
   self.last_refresh=Instant::now();
  }
  ctx.request_repaint_after(Duration::from_secs(15));
  if self.account.user().is_some(){
   egui::TopBottomPanel::top("mast").frame(egui::Frame::new().fill(surface(dark)).inner_margin(egui::Margin::symmetric(16,10))).show(ctx,|ui|{
    // GameActivity draws beneath the Android status bar on some devices.
    ui.add_space(24.0);
    ui.horizontal(|ui|{
     ui.label(RichText::new("✚").size(29.0).strong().color(accent(dark)));
     ui.label(RichText::new("MedLedger.").size(22.0).strong().color(foreground(dark)));
    });
   });
   egui::TopBottomPanel::top("navigation").frame(egui::Frame::new().fill(surface(dark)).stroke(egui::Stroke::new(1.0,outline(dark))).inner_margin(egui::Margin::symmetric(16,7))).show(ctx,|ui|{
    ui.horizontal(|ui|{
     ui.menu_button("☰ Menu",|ui|{
      ui.set_min_width(190.0);
      for page in [Page::Overview,Page::Issue,Page::Register,Page::Inventory,Page::Employees,Page::Medical,Page::Sampling,Page::Reports,Page::Activity,Page::Movements,Page::Settings]{
       if ui.button(page.title()).clicked(){self.page=page;self.search.clear();ui.close();}
      }
     });
     ui.separator();
     ui.label(RichText::new(self.page.title()).strong().color(accent(dark)));
    });
   });
  }
  // GameActivity may draw under the phone's gesture or three-button navigation bar.
  egui::TopBottomPanel::bottom("android-navigation-inset").frame(egui::Frame::new().fill(if dark{Color32::from_rgb(17,25,30)}else{PAPER})).show(ctx,|ui|{ui.add_space(40.0);});
  if self.page!=self.last_page{self.last_page=self.page;self.scroll_epoch=self.scroll_epoch.wrapping_add(1);}
  egui::CentralPanel::default().frame(egui::Frame::new().fill(if dark{Color32::from_rgb(17,25,30)}else{PAPER}).inner_margin(egui::Margin::symmetric(16,20))).show(ctx,|ui|{
   let content_width=(ctx.content_rect().width()-32.0).clamp(1.0,760.0);
   egui::ScrollArea::vertical().id_salt(("clinic-content",self.scroll_epoch)).show(ui,|ui|{
    ui.set_width(content_width);
    if !self.message.is_empty(){
     egui::Frame::new().fill(raised(dark)).stroke(egui::Stroke::new(1.0,outline(dark))).corner_radius(6).inner_margin(egui::Margin::symmetric(12,8)).show(ui,|ui|{
      ui.set_max_width((content_width-24.0).max(1.0));ui.label(RichText::new(&self.message).color(accent(dark)));
     });ui.add_space(16.0);
    }
    if self.account.user().is_none(){self.authenticate(ui);return;}
    ui.label(RichText::new(if self.page==Page::Issue{"CLINIC WORKSPACE"}else{"HOTEL CLINIC · MEDICINE MANAGEMENT"}).size(10.0).strong().color(accent(dark)));
    ui.add_space(4.0);
    ui.label(RichText::new(if self.page==Page::Overview{"A healthier team, well recorded."}else{self.page.title()}).size(25.0*self.font_size).strong().color(foreground(dark)));
    if self.page!=Page::Issue{
     let description=match self.page{
      Page::Overview=>"Your medicine stock and employee care, in one place.",
      Page::Inventory=>"Track every medicine, batch, and expiry date.",
      Page::Employees=>"A single employee record for every clock ID.",
      Page::Medical=>"Hiring tests, medical reports and fitness certificates.",
      Page::Sampling=>"Random monthly lists with a separate rotation for each sampling type.",
      Page::Settings=>"Make the clinic and printed slips your own.",
      _=>"A clear record of every medicine issued and received.",
     };
     ui.label(RichText::new(description).color(subdued(dark)));
    }
    ui.add_space(20.0);
    if self.page==Page::Overview{
     if Self::button(ui,"+ Issue medicine"){self.page=Page::Issue;}
     ui.add_space(18.0);
    }else if self.page!=Page::Issue{
     if Self::button(ui,"+ Issue medicine"){self.page=Page::Issue;}
     ui.add_space(18.0);
    }
    match self.page{
     Page::Overview=>self.overview(ui),Page::Issue=>self.issue(ui),Page::Register=>self.list(ui,"issues"),
     Page::Inventory=>self.inventory(ui),Page::Employees=>self.employees(ui),Page::Medical=>self.medical(ui),
     Page::Sampling=>self.sampling(ui),Page::Reports=>self.reports(ui),Page::Activity=>self.history(ui,"activity"),
     Page::Movements=>self.history(ui,"movements"),Page::Settings=>self.settings(ui),
     Page::More=>{for page in [Page::Register,Page::Employees,Page::Sampling,Page::Reports,Page::Activity,Page::Movements,Page::Settings]{if Self::button(ui,page.title()){self.page=page;}}}
    }
   });
  });
 }
}
