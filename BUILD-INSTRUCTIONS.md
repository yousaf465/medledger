MedLedger 2.1 update: read SHARED-ACCOUNTS-SETUP.md first. Shared logins replace free-text operator names and legacy phone entry. Earlier release details below apply only where not superseded.

# MedLedger Local — complete desktop source

This contains the editable source for the offline Windows medicine inventory app,
including its interface, SQLite storage, backup and restore, dispensing slips,
Electron desktop integration, tests, and build scripts. No employee or clinic
records are included. The hosted online edition is a separate application.

## Build and run

Use Windows 10/11 64-bit with Node.js 24 LTS and npm installed. Extract this folder,
open a terminal here, and run:

```powershell
npm ci
npm test
npm run build
npm start
```

Internet is needed to install development dependencies. Normal use of the built
app is offline. `npm ci` downloads the Electron runtime for the build computer.
Do not use `--ignore-scripts` when preparing a runnable Electron installation.

## Create a Windows EXE folder

On Windows, run:

```powershell
npm run package:win
```

On a normal x64 Windows computer, the output is:

```text
release/MedLedger-win-x64/MedLedger.exe
```

Keep the entire output folder together. Zip the folder for distribution. This is
a portable EXE distribution, not an installer. The script does not code-sign the
application. It refuses to overwrite an existing release folder.

## Source map

| File | Purpose |
|---|---|
| `ui/App.tsx` | Screens, forms, inventory, dispensing register, thermal receipt |
| `ui/clinic.css` | Responsive styling and thermal print styles |
| `ui/index.tsx` | React entry point |
| `main.cjs` | Desktop window, IPC, native backup dialogs and local file access |
| `preload.cjs` | Restricted interface between the UI and desktop process |
| `store.cjs` | SQLite persistence, validation, stock transactions and backups |
| `test.cjs` | Persistence, stock, expiry, rollback and backup/restore tests |
| `build.cjs` | Builds the offline UI into `dist/` |
| `package-windows.cjs` | Assembles the Windows runtime and application |
| `package.json` / `package-lock.json` | Dependencies and reproducible install |
| `README.txt` | User instructions, local storage and limitations |
| `dist/` | Prebuilt UI; regenerate after editing source |

## Data location

Windows data is saved separately from the source and executable:

```text
%APPDATA%\MedLedger Local\data\clinic.sqlite
```

Settings provides Export backup, Restore backup and Open data folder. Export a
backup before development against real records. Running this source under the
same Windows account uses the same data location as the packaged app. Tests use
isolated temporary databases and delete only their own test directories.

Staff names are operator-entered. There is no separate staff login or encrypted desktop database. The Android companion uses a paired TLS connection to this PC. Version 1.4 adds encrypted file-based offline replication between Windows PCs. Existing online-site data is not imported. Read OFFLINE-SYNC-SETUP.md before pairing. See README.txt for current
functional limits and printer setup. Windows execution and physical thermal
printing require a test on the intended PC and printer.

Third-party libraries retain their own licenses. The project is marked UNLICENSED
(private source); that setting does not grant public redistribution rights for
third-party components beyond their respective licenses.

For the Android companion, pairing, Google Drive backup-folder setup and current validation, see SETUP-ANDROID-AND-DRIVE.md.

## Version 1.2 additions
`ui/EmployeeImport.tsx` handles Excel preview and mapping. `ui/Reports.tsx` displays desktop reports. `reports.cjs` supplies shared aggregation to the desktop bundle and LAN API. `reports-test.cjs` covers imports and report calculations. Run `npm run build` before `npm test` when changing LAN code, because the LAN tests load the bundled server.

Android builds use `android/build-apk.py`. Restore the original signing/ directory from the separate private signing ZIP before building an update; never include that directory in public source archives. Version 1.2 uses versionCode 2. See UPDATE-1.2.md.

## Version 1.4 offline synchronization
`sync.cjs` stores a per-clinic baseline, device identity, and immutable changes in SQLite. The main process exchanges AES-256-GCM files with the selected folder; the renderer never handles filesystem paths directly. `ui/OfflineSync.tsx` provides setup, status and conflict review. `sync-test.cjs` uses separate temporary databases and separate simulated Drive folders, including delayed, repeated and damaged delivery.

No external sync server or npm dependency was added. Google Drive for desktop provides transport; use an offline-available dedicated folder. Android source remains at 1.3.1, compatible with the Windows 1.4 LAN API.

## Version 1.5 appearance
`appearance.cjs` validates and stores display preferences in `data/appearance.json`, separate from the shared clinical ledger. `ui/Appearance.tsx` applies theme/font choices; `ui/clinic.css` defines semantic light/dark palettes and print overrides. System mode uses `prefers-color-scheme` and follows live Windows appearance changes. No web fonts or additional dependencies are used.

## Version 1.6
`staff.cjs` derives the searchable staff list from employees, dispensing and movements. It is bundled into the UI and LAN API. `ui/StaffPicker.tsx` supplies Windows controls. Android MainActivity contains the equivalent partial-name dropdown and local appearance preferences. APK versionCode is 5, versionName 1.6.0; preserve the original private signing key to update installed apps.

## Docker / web edition
Docker and Compose support are included. Read DOCKER-README.md for browser login, persistent data, migration, backups, recovery and limitations. `npm run build:web`, `npm run start:web`, and `npm run test:web` build, serve and test the web edition. Desktop and Android build instructions remain applicable to their separate clients.

## Version 2.0 shared server sync
Read REALTIME-SYNC-SETUP.md. `model.cjs` and `replication.cjs` contain the portable validation/replay code; `central-core.cjs` and `central-client.cjs` connect Windows to Docker. `replica.cjs` supplies the Android offline model. `android/build-ui.cjs` packages the React UI and portable replica into APK assets; run it after UI/model changes before compiling Android. `android/build-apk.py` now invokes that UI build and embeds the assets. Install Node dependencies first (`npm ci --ignore-scripts` is sufficient for Android/Docker UI builds). Android versionCode 6 uses the original signing key. `MainActivity.java` implements the local SQLite and network bridge; `LegacyActivity.java` retains the prior LAN-client UI and pending-entry recovery. Run `node build.cjs`, `node web/build.cjs`, `node android/build-ui.cjs`, then `npm test`.
