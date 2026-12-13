Windows desktop migration to Tauri 2 and Rust. Download **MedLedger-Rust-Setup.exe** to install. The user interface, SQLite data, signed offline sessions and Docker sync protocol are retained. The existing JavaScript clinic service runs privately in a bundled Node runtime; further service migration to Rust remains future work. Electron is no longer bundled in this Windows installer. Existing data remains in `%APPDATA%\MedLedger Local\data`; do not uninstall with data deletion or clear that folder.

Android and Docker are unchanged; use the v2.3.0 APK and Docker image from the [previous release](https://github.com/yousaf465/medledger/releases/tag/v2.3.0). Update the Docker server to 2.3.0 first and sign in once online to renew offline authorization.

The installer is not Authenticode-signed. The build checks the application suite and bundles a local Node runtime. Physical Windows, printer and Google Drive folder testing is recommended before wider rollout.
