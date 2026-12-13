# Windows desktop (Tauri/Rust)

`src-tauri/` contains the Rust host and `desktop/bridge.js` maps the existing `window.clinic` interface to Tauri commands. `desktop/worker.cjs` runs the existing SQLite, offline account, sync and backup implementation in a private bundled Node subprocess over standard input/output. Electron is not needed for the Windows build. This is a desktop shell migration; the core service is still JavaScript.

## Build on Windows

Install Node.js 24, Rust and the Windows C++ build tools required by Tauri. Run `npm ci`, copy `node.exe` into `desktop/runtime/node.exe`, then run `npm run package:win`. The NSIS installer is generated in `src-tauri/target/release/bundle/nsis/`. GitHub Actions performs these steps for releases. Current clinic data remains at `%APPDATA%\MedLedger Local\data`.

The main interface stays local; no browser network calls or external web content are needed. The worker receives only whitelisted clinic operations, and file dialogs run in the Rust host. Sync requests to the configured Docker server are performed by the worker. The Windows app remains usable when that server is offline.
