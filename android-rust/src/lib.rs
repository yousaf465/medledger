//! Native Android MedLedger preview. Uses the same Rust record, account and
//! replication code as the Windows native client, in a separate app sandbox.
#[path = "../../native-rust/src/ledger.rs"] mod ledger;
#[path = "../../native-rust/src/account.rs"] mod account;
#[path = "../../native-rust/src/record.rs"] mod record;
#[path = "../../native-rust/src/replication.rs"] mod replication;
#[path = "../../native-rust/src/medical.rs"] mod medical;
#[path = "../../native-rust/src/central.rs"] mod central;
#[path = "../../native-rust/src/mutation.rs"] mod mutation;
#[path = "../../native-rust/src/files.rs"] mod files;
#[path = "../../native-rust/src/reports.rs"] mod reports;
mod ui;

#[cfg(target_os = "android")]
#[no_mangle]
pub fn android_main(app: winit::platform::android::activity::AndroidApp) {
    let folder = app.internal_data_path().expect("private Android storage").join("medledger");
    let options = eframe::NativeOptions { android_app: Some(app.clone()), ..Default::default() };
    let result = eframe::run_native("MedLedger", options, Box::new(move |cc| {
        Ok(Box::new(ui::Clinic::new(cc, folder.clone(), app.clone())))
    }));
    if let Err(error) = result { eprintln!("MedLedger Android: {error}"); }
}
