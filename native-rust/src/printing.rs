//! ESC/POS thermal slips. Never send these bytes to a printer not explicitly
//! configured as an ESC/POS device; Windows GDI/PDF printing is separate.
use serde_json::Value;
fn safe(input:&str)->String{input.chars().map(|c|if c.is_ascii_graphic()||c==' '{c}else{'?'}).collect()}
fn line(out:&mut Vec<u8>,value:&str,width:usize){for chunk in safe(value).as_bytes().chunks(width){out.extend_from_slice(chunk);out.push(b'\n');}}
pub fn slip(receipt:&Value,width_mm:u32)->Result<Vec<u8>,String>{
 let columns=match width_mm{58=>30,80=>42,_=>return Err("Select 58 mm or 80 mm thermal paper.".into())};
 let required=|path:&[&str]|->Result<String,String>{let mut v=receipt;for part in path{v=v.get(*part).ok_or("Invalid dispensing slip")?;}v.as_str().map(str::to_owned).ok_or("Invalid dispensing slip".into())};
 let mut bytes=vec![0x1b,b'@'];bytes.extend_from_slice(&[0x1b,b'a',1]);line(&mut bytes,&required(&["hotel"])?,columns);line(&mut bytes,"MEDICINE ISSUE SLIP",columns);bytes.extend_from_slice(&[0x1b,b'a',0]);line(&mut bytes,&"-".repeat(columns),columns);
 line(&mut bytes,&format!("Slip: {}",required(&["number"])?),columns);line(&mut bytes,&format!("Date: {}",required(&["at"])?),columns);line(&mut bytes,&format!("Employee: {}",required(&["employee","name"])?),columns);line(&mut bytes,&format!("Clock ID: {}",required(&["employee","clock"])?),columns);
 line(&mut bytes,&"-".repeat(columns),columns);let items=receipt["items"].as_array().ok_or("Invalid slip items")?;if items.is_empty(){return Err("No medicine on slip.".into());}
 for item in items{let name=item["name"].as_str().ok_or("Invalid medicine name")?;let quantity=item["quantity"].as_u64().ok_or("Invalid quantity")?;line(&mut bytes,&format!("{} x {} {}",name,quantity,item["unit"].as_str().unwrap_or("")),columns);let instructions=item["instructions"].as_str().unwrap_or("");if !instructions.is_empty(){line(&mut bytes,instructions,columns);}}
 line(&mut bytes,&"-".repeat(columns),columns);line(&mut bytes,&format!("Dispensed by: {}",required(&["staff"])?) ,columns);line(&mut bytes,"Signature: ___________________",columns);bytes.extend_from_slice(b"\n\n\n");bytes.extend_from_slice(&[0x1d,b'V',0]);Ok(bytes)
}
#[cfg(windows)]
pub fn print_escpos(printer:&str,bytes:&[u8])->Result<(),String>{
 use std::{ffi::c_void,os::windows::ffi::OsStrExt};
 #[repr(C)]struct DocInfo{document:*const u16,output:*const u16,datatype:*const u16}
 #[link(name="Winspool")]
 unsafe extern "system" {fn OpenPrinterW(name:*mut u16,handle:*mut *mut c_void,defaults:*const c_void)->i32;fn StartDocPrinterW(handle:*mut c_void,level:u32,info:*const u8)->u32;fn WritePrinter(handle:*mut c_void,data:*const c_void,size:u32,written:*mut u32)->i32;fn EndDocPrinter(handle:*mut c_void)->i32;fn ClosePrinter(handle:*mut c_void)->i32;}
 if printer.trim().is_empty()||printer.len()>160||printer.contains('\0'){return Err("Choose an installed ESC/POS thermal printer.".into());}let mut name:Vec<u16>=std::ffi::OsStr::new(printer).encode_wide().chain(Some(0)).collect();let mut handle=std::ptr::null_mut();
 // Safety: all pointers remain live for the duration of the synchronous spooler calls.
 unsafe{if OpenPrinterW(name.as_mut_ptr(),&mut handle,std::ptr::null())==0{return Err(format!("Cannot open thermal printer: {}",std::io::Error::last_os_error()));}
 let title:Vec<u16>="MedLedger medicine slip\0".encode_utf16().collect();let datatype:Vec<u16>="RAW\0".encode_utf16().collect();let info=DocInfo{document:title.as_ptr(),output:std::ptr::null(),datatype:datatype.as_ptr()};
 let job=StartDocPrinterW(handle,1,(&info as *const DocInfo).cast::<u8>());if job==0{let e=std::io::Error::last_os_error();ClosePrinter(handle);return Err(format!("Cannot start thermal print job: {e}"));}
 let mut written=0u32;let ok=WritePrinter(handle,bytes.as_ptr().cast::<c_void>(),bytes.len() as u32,&mut written);let error=std::io::Error::last_os_error();EndDocPrinter(handle);ClosePrinter(handle);if ok==0||written as usize!=bytes.len(){return Err(format!("Thermal printer did not accept the complete slip: {error}"));}}
 Ok(())
}
#[cfg(test)]mod tests{use super::*;use serde_json::json;#[test]fn slip_has_name_signature_and_paper_width(){let r=json!({"hotel":"Hotel","number":"RX-001","at":"2026-12-13T06:00:00Z","employee":{"name":"Alice","clock":"C1"},"staff":"Dr A","items":[{"name":"Tablet","quantity":2,"unit":"Tab","instructions":"After food"}]});let text=String::from_utf8_lossy(&slip(&r,58).unwrap()).to_string();assert!(text.contains("Dispensed by: Dr A"));assert!(text.contains("Signature:"));assert!(text.contains("Clock ID: C1"));assert!(slip(&r,80).unwrap().len()>text.len());}}
