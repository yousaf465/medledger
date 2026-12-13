# Native Rust Windows rewrite (draft)

This is a native `eframe`/`egui` Windows application with Rust implementations of local SQLite storage, shared account sign-in, dispensing, thermal slip data, reports, medical records, scans, backup, and Docker synchronization. It uses the existing MedLedger server protocol and local database schema. The production installer on `main` remains the supported application.

The Windows CI job compiles the app and runs unit tests plus a server integration test: pair a device, sign in, save records while online and offline, reconnect, and synchronize a dispensing slip. It does **not** test a physical thermal printer or a user-driven GUI session.

The rewrite is incomplete. Before replacing the published Windows app, finish and verify employee Excel import, conflict review, restoring backups, fitness certificate PDF printing, the offline folder sync migration path, and physical printer testing. Medical records and sample selection also require broader server-level tests. Do not use this draft binary with real clinic records.

The [native preview prereleases](https://github.com/yousaf465/medledger/releases?q=native-preview) contain a ready-to-install Windows `.exe`; Rust and Node are only needed by the GitHub build runner. The preview installs alongside the production app and stores its **separate** test database under `%APPDATA%\MedLedger Native Preview\data`. Uninstalling retains this test data for backup or manual cleanup. Pair the preview only with a disposable test server, then try employee and medicine entry, offline dispensing, sync, corrections, reports, medical records, appearance and printing. Excel import, backup restore and fitness certificate PDF are not yet present in the preview.

Run on Windows:

```powershell
cargo test --manifest-path native-rust/Cargo.toml
cargo run --release --manifest-path native-rust/Cargo.toml
```

Pair against a MedLedger Docker server and sign in online once before using offline entry. Use a separate test server and test database while this branch is in draft.
