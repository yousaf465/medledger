# Native Rust Windows rewrite (draft)

This is a native `eframe`/`egui` Windows application with Rust implementations of local SQLite storage, shared account sign-in, dispensing, thermal slip data, reports, medical records, scans, backup, and Docker synchronization. It uses the existing MedLedger server protocol and local database schema. The production installer on `main` remains the supported application.

The Windows CI job compiles the app and runs unit tests plus a server integration test: pair a device, sign in, save records while online and offline, reconnect, and synchronize a dispensing slip. It does **not** test a physical thermal printer or a user-driven GUI session.

The rewrite is incomplete. Before replacing the published Windows app, finish and verify the remaining interface and data paths, including employee Excel import, corrections and conflict review, restoring backups, fitness certificate PDF printing, font choices and saved appearance, the offline folder sync migration path, and physical printer testing. Medical records and sample selection also require broader server-level tests. Do not use this draft binary with real clinic records.

Run on Windows:

```powershell
cargo test --manifest-path native-rust/Cargo.toml
cargo run --release --manifest-path native-rust/Cargo.toml
```

The app stores local data under `%APPDATA%\MedLedger Local\data`. Pair against a MedLedger Docker server and sign in online once before using offline entry. Use a separate test server and test database while this branch is in draft.
