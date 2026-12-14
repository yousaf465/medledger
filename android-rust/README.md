# MedLedger native Rust Android preview

This is a **separate test app** (`local.medledger.rustpreview`). It does not open or replace the installed MedLedger Android application's private database. It uses eframe/egui for the visible UI and Rust for SQLite records, shared-account login and the Docker sync journal. The colours, mobile cards and bottom navigation follow the user's MCPS Rx Pad design reference. The MedLedger workflow names and tabs follow the existing app.

The first preview covers pairing, online/offline login, overview, employee entry and search, medicine entry and restock, dispensing with a disease/symptom field, slip viewing, reports, monthly sampling draws, activity, and sync. The medical profile view is currently read-only. Before it is suitable for live clinic use it still needs native Android scan selection, certificate/PDF and thermal printing, richer medical entry, conflict review, Google Drive folder selection, account management, and a migration plan from the existing Android app. Do not enter real records in this preview.

Rust sources under `native-rust/src` are shared with the Windows rewrite. They must be tested against the same Docker sync server. Build with Android SDK/NDK, Rust `aarch64-linux-android` target and eframe's `android-native-activity` backend. The app's private SQLite database and JSON backups stay in its own Android sandbox.
