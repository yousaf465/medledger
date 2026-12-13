use crate::{App,backup,central,ui_shell};
use eframe::egui::{self,RichText};
use serde_json::{json,Value};

impl App {
 pub(crate) fn settings_screen(&mut self,ui:&mut egui::Ui){
  ui.set_max_width(790.0);
  ui_shell::card(self.dark).show(ui,|ui|self.appearance_section(ui));
  ui.add_space(18.0);
  ui_shell::card(self.dark).show(ui,|ui|self.server_section(ui));
  ui.add_space(18.0);
  ui_shell::card(self.dark).show(ui,|ui|self.backup_section(ui));
  if self.account.user().is_some_and(|u|u["role"]=="admin"){
   ui.add_space(18.0);
   ui_shell::card(self.dark).show(ui,|ui|self.users_section(ui));
  }
 }

 fn appearance_section(&mut self,ui:&mut egui::Ui){
  ui.heading("Appearance");ui.label("Choose your theme and font. Changes apply immediately and are saved on this computer.");ui.add_space(16.0);
  let before=(self.dark,self.font_scale,self.font_choice.clone(),self.printer_name.clone());
  ui.columns(2,|columns|{
   columns[0].label(RichText::new("Theme").strong());columns[0].checkbox(&mut self.dark,"Dark mode");
   columns[1].label(RichText::new("App font").strong());egui::ComboBox::from_id_salt("app-font").selected_text(&self.font_choice).show_ui(&mut columns[1],|ui|{for font in ["Segoe UI","Arial","Calibri","Verdana","Tahoma","Georgia","Courier New","Default"]{ui.selectable_value(&mut self.font_choice,font.into(),font);}});
  });ui.add_space(12.0);
  ui.label(RichText::new("Font size").strong());ui.add(egui::Slider::new(&mut self.font_scale,0.85..=1.5).show_value(false).text("Size"));ui.label(format!("{}%",(self.font_scale*100.0).round()));
  ui.add_space(16.0);ui.group(|ui|{ui.label(RichText::new("Medicine inventory & dispensing").strong());ui.label("Employee: Ayesha Khan · Clock ID: 00127");ui.label("Stock: 250 tablets · Batch: RS-204");ui.label("Aa Bb Cc · 0123456789");});
  ui.add_space(12.0);ui.label(RichText::new("Thermal slips always print black on white using a fixed-width font.").small());
  ui.add_space(16.0);ui.separator();ui.add_space(10.0);ui.heading("Thermal printer");ui.label("Windows printer name for 58/80 mm ESC/POS slips");ui.add_sized([360.0,30.0],egui::TextEdit::singleline(&mut self.printer_name));ui.label(RichText::new("Choose an installed ESC/POS printer. An A4 office printer cannot receive RAW slips.").small());
  if before!=(self.dark,self.font_scale,self.font_choice.clone(),self.printer_name.clone()){
   if let Err(e)=self.ledger.save_appearance(&json!({"dark":self.dark,"font":self.font_choice,"scale":self.font_scale,"printer":self.printer_name})){self.notice=format!("Could not save appearance settings: {e}");}
  }
 }

 fn server_section(&mut self,ui:&mut egui::Ui){
  ui.heading("Docker server · live & offline sync");ui.label("Local entries remain available when the server disconnects and synchronize when it returns.");ui.add_space(13.0);
  ui.label(if self.sync_status.is_empty(){"Checking connection…"}else{&self.sync_status});
  ui.horizontal(|ui|{if ui.button("Sync now").clicked(){self.sync_status=match central::exchange(&mut self.ledger){Ok(_)=>{self.refresh();"Server synchronized".into()},Err(e)=>format!("Offline: {e}")};}if ui.button("Refresh local records").clicked(){self.refresh();}});
 }

 fn backup_section(&mut self,ui:&mut egui::Ui){
  ui.heading("Local and Google Drive backup");ui.label("Export a complete JSON backup, or choose a Google Drive for desktop folder for automatic copies.");ui.add_space(13.0);
  if ui.button("Export complete JSON backup").clicked(){if let Some(file)=rfd::FileDialog::new().set_file_name("MedLedger-backup.json").add_filter("MedLedger backup", &["json"]).save_file(){self.notice=match self.ledger.backup_to(&file){Ok(())=>format!("Backup saved: {}",file.display()),Err(e)=>e};}}
  let folder=backup::destination(&self.ledger).ok().flatten();ui.add_space(8.0);ui.label(format!("Drive for desktop folder: {}",folder.as_ref().map(|p|p.display().to_string()).unwrap_or_else(||"Not configured".into())));
  ui.horizontal_wrapped(|ui|{if ui.button("Choose Google Drive backup folder").clicked(){if let Some(path)=rfd::FileDialog::new().pick_folder(){self.notice=match backup::choose(&self.ledger,&path).and_then(|_|backup::run(&self.ledger)){Ok(_)=>"Drive folder backup configured.".into(),Err(e)=>e};}}if folder.is_some(){if ui.button("Back up now").clicked(){self.notice=match backup::run(&self.ledger){Ok(Some(path))=>format!("Backup saved: {}",path.display()),Ok(None)=>"No folder configured.".into(),Err(e)=>e};}if ui.button("Disable automatic backups").clicked(){self.notice=match backup::disable(&self.ledger){Ok(())=>"Automatic backup disabled.".into(),Err(e)=>e};}}});
  ui.add_space(8.0);ui.label(RichText::new(format!("Local data: {}",self.ledger.folder.display())).small());
 }

 fn users_section(&mut self,ui:&mut egui::Ui){
  ui.heading("Shared user accounts");ui.label("Accounts work across Windows, Android and the web. The display name appears on dispensing slips.");ui.add_space(13.0);
  ui.horizontal(|ui|{if ui.button("Refresh users").clicked(){self.load_users();}if ui.button("+ Add user").clicked(){self.user_id.clear();self.user_username.clear();self.user_name.clear();self.user_password.clear();self.user_role="staff".into();self.user_enabled=true;self.user_form_open=true;}});
  ui.add_space(12.0);
  let users=self.users.clone();if users.is_empty(){ui.label("Load the user list while signed in online as an administrator.");}
  else{egui::Grid::new("shared-users").striped(true).min_col_width(100.0).show(ui,|ui|{for head in ["USERNAME","DISPLAY NAME","ROLE","STATUS",""]{ui.label(RichText::new(head).small().strong());}ui.end_row();for user in users{ui.label(user["username"].as_str().unwrap_or(""));ui.label(user["name"].as_str().unwrap_or(""));ui.label(user["role"].as_str().unwrap_or(""));ui.label(if user["enabled"]==true{"Enabled"}else{"Disabled"});if ui.button("Edit").clicked(){self.user_id=user["id"].as_str().unwrap_or("").into();self.user_username=user["username"].as_str().unwrap_or("").into();self.user_name=user["name"].as_str().unwrap_or("").into();self.user_role=user["role"].as_str().unwrap_or("staff").into();self.user_enabled=user["enabled"]==true;self.user_password.clear();self.user_form_open=true;}ui.end_row();}});}
  if self.user_form_open{ui.add_space(18.0);ui.separator();ui.heading(if self.user_id.is_empty(){"Add shared user"}else{"Edit shared user"});ui.add_space(10.0);
   ui.columns(2,|columns|{columns[0].label("Username");columns[0].add_sized([275.0,30.0],egui::TextEdit::singleline(&mut self.user_username));columns[1].label("Display name for slips");columns[1].add_sized([275.0,30.0],egui::TextEdit::singleline(&mut self.user_name));});ui.add_space(10.0);
   egui::ComboBox::from_label("Role").selected_text(&self.user_role).show_ui(ui,|ui|{for role in ["staff","clinician","admin"]{ui.selectable_value(&mut self.user_role,role.into(),role);}});ui.checkbox(&mut self.user_enabled,"Account enabled");ui.label(if self.user_id.is_empty(){"Password"}else{"New password (leave blank to keep current password)"});ui.add_sized([360.0,30.0],egui::TextEdit::singleline(&mut self.user_password).password(true));
   ui.horizontal(|ui|{if ui.button("Save user").clicked(){let input=json!({"id":if self.user_id.is_empty(){Value::Null}else{json!(self.user_id)},"username":self.user_username,"name":self.user_name,"role":self.user_role,"enabled":self.user_enabled,"password":self.user_password});self.notice=match self.account.token.as_deref(){Some(token)=>match central::users(&self.ledger,token,Some(&input)){Ok(result)=>{self.users=result["users"].as_array().cloned().unwrap_or_default();self.user_password.clear();self.user_id.clear();self.user_form_open=false;"User saved.".into()},Err(e)=>e},None=>"Sign in online as administrator to manage users.".into()};}if ui.button("Cancel").clicked(){self.user_form_open=false;self.user_password.clear();}});
  }
 }

 fn load_users(&mut self){self.notice=match self.account.token.as_deref(){Some(token)=>match central::users(&self.ledger,token,None){Ok(result)=>{self.users=result["users"].as_array().cloned().unwrap_or_default();"User list refreshed.".into()},Err(e)=>e},None=>"Sign in online as administrator to manage users.".into()};}
}
