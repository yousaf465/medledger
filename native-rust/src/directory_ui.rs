use crate::{App,Tab,ui_shell};
use eframe::egui::{self,RichText};
use serde_json::json;

impl App {
 pub(crate) fn employees_screen(&mut self,ui:&mut egui::Ui){
  ui_shell::card(self.dark).show(ui,|ui|{
   ui.horizontal(|ui|{ui.heading("Employee directory");ui.label(format!("{} employees",self.state["employees"].as_array().map_or(0,Vec::len)));});
   ui.add_space(8.0);ui.horizontal(|ui|{ui.label("Search by clock ID or partial name");ui.add_sized([280.0,30.0],egui::TextEdit::singleline(&mut self.search));});ui.add_space(12.0);
   let rows=self.rows("employees").into_iter().cloned().collect::<Vec<_>>();
   if rows.is_empty(){ui.label("No matching employees. Add the first employee using the button above.");}else{
    egui::Grid::new("employee-directory").striped(true).min_col_width(150.0).show(ui,|ui|{for head in ["CLOCK ID","EMPLOYEE","DEPARTMENT",""]{ui.label(RichText::new(head).small().strong());}ui.end_row();for e in rows{ui.label(e["clock"].as_str().unwrap_or(""));ui.label(RichText::new(e["name"].as_str().unwrap_or("")).strong());ui.label(e["department"].as_str().unwrap_or(""));if ui.button("Correct").clicked(){self.begin_edit("editEmployee",&e);}ui.end_row();}});
   }
   self.edit_record(ui);
  });
 }

 pub(crate) fn inventory_screen(&mut self,ui:&mut egui::Ui){
  ui_shell::card(self.dark).show(ui,|ui|{
   ui.heading("Medicine inventory");ui.label("Track every medicine batch, expiry date and quantity.");ui.add_space(10.0);ui.horizontal(|ui|{ui.label("Search medicine or batch");ui.add_sized([290.0,30.0],egui::TextEdit::singleline(&mut self.search));});ui.add_space(12.0);
   let rows=self.rows("medicines").into_iter().cloned().collect::<Vec<_>>();
   if rows.is_empty(){ui.label("No matching medicine batches. Add medicine using the button above.");}else{
    egui::Grid::new("medicine-directory").striped(true).min_col_width(95.0).show(ui,|ui|{for head in ["MEDICINE","STRENGTH","BATCH","EXPIRY","STOCK","REORDER",""]{ui.label(RichText::new(head).small().strong());}ui.end_row();for m in rows{ui.label(RichText::new(m["name"].as_str().unwrap_or("")).strong());ui.label(m["strength"].as_str().unwrap_or(""));ui.label(m["batch"].as_str().unwrap_or(""));ui.label(m["expiry"].as_str().unwrap_or(""));ui.label(format!("{} {}",m["stock"],m["unit"].as_str().unwrap_or("")));ui.label(m["minimum"].to_string());ui.horizontal(|ui|{if ui.button("Receive").clicked(){self.restock_id=m["id"].as_str().unwrap_or("").into();}if ui.button("Correct").clicked(){self.begin_edit("editMedicine",&m);}});ui.end_row();}});
   }
   if !self.restock_id.is_empty(){ui.add_space(18.0);ui.separator();ui.heading("Receive stock");ui.label("Add quantity to the same medicine batch.");ui.horizontal(|ui|{ui.label("Quantity");ui.add_sized([120.0,30.0],egui::TextEdit::singleline(&mut self.restock_amount));if ui.button("Save restock").clicked(){let staff=self.account.user().and_then(|u|u["name"].as_str()).unwrap_or("");let data=json!({"id":self.restock_id,"quantity":self.restock_amount,"staff":staff});self.add("restock",data);if self.notice.starts_with("Record saved"){self.restock_id.clear();self.restock_amount.clear();}}if ui.button("Cancel").clicked(){self.restock_id.clear();}});}
   self.edit_record(ui);
  });
 }

 pub(crate) fn entry_dialogs(&mut self,ctx:&egui::Context){let Some(kind)=self.entry_modal else{return};let mut close=false;egui::Window::new(if kind==Tab::Employees{"Add employee"}else{"Add medicine batch"}).collapsible(false).resizable(false).default_width(520.0).show(ctx,|ui|{
  ui.add_space(8.0);
  if kind==Tab::Employees{ui.label("Employee full name");ui.add_sized([450.0,30.0],egui::TextEdit::singleline(&mut self.employee_name));ui.label("Clock ID");ui.add_sized([450.0,30.0],egui::TextEdit::singleline(&mut self.employee_clock));ui.label("Department (optional)");ui.add_sized([450.0,30.0],egui::TextEdit::singleline(&mut self.employee_department));}
  else{ui.columns(2,|columns|{columns[0].label("Medicine name");columns[0].add_sized([210.0,30.0],egui::TextEdit::singleline(&mut self.medicine_name));columns[1].label("Strength");columns[1].add_sized([210.0,30.0],egui::TextEdit::singleline(&mut self.medicine_strength));});ui.columns(2,|columns|{columns[0].label("Batch number");columns[0].add_sized([210.0,30.0],egui::TextEdit::singleline(&mut self.medicine_batch));columns[1].label("Expiry (YYYY-MM-DD)");columns[1].add_sized([210.0,30.0],egui::TextEdit::singleline(&mut self.medicine_expiry));});ui.columns(2,|columns|{columns[0].label("Unit");columns[0].add_sized([210.0,30.0],egui::TextEdit::singleline(&mut self.medicine_unit));columns[1].label("Opening quantity");columns[1].add_sized([210.0,30.0],egui::TextEdit::singleline(&mut self.medicine_stock));});ui.label("Low-stock threshold");ui.add_sized([210.0,30.0],egui::TextEdit::singleline(&mut self.medicine_minimum));ui.label(format!("Received by: {}",self.account.user().and_then(|u|u["name"].as_str()).unwrap_or("")));}
  if !self.notice.is_empty()&&!self.notice.starts_with("Record saved"){ui.colored_label(egui::Color32::from_rgb(220,105,105),&self.notice);}ui.add_space(15.0);ui.horizontal(|ui|{if ui.button("Cancel").clicked(){close=true;}if ui.button("Save record").clicked(){if kind==Tab::Employees{let data=json!({"name":self.employee_name,"clock":self.employee_clock,"department":self.employee_department});self.add("employee",data);if self.notice.starts_with("Record saved"){self.employee_name.clear();self.employee_clock.clear();self.employee_department.clear();close=true;}}else{let data=json!({"name":self.medicine_name,"strength":self.medicine_strength,"batch":self.medicine_batch,"expiry":self.medicine_expiry,"unit":self.medicine_unit,"stock":self.medicine_stock,"minimum":self.medicine_minimum});self.add("medicine",data);if self.notice.starts_with("Record saved"){self.medicine_name.clear();self.medicine_batch.clear();self.medicine_stock.clear();close=true;}}}});
 });if close{self.entry_modal=None;}}
}
