MedLedger 2.1 update: read SHARED-ACCOUNTS-SETUP.md first. Shared logins replace free-text operator names and legacy phone entry. Earlier release details below apply only where not superseded.

VERSION 2.0: See REALTIME-SYNC-SETUP.md first for Docker + Windows + Android live/offline sync.
Older release notes below describe legacy modes.

MEDLEDGER LOCAL - WINDOWS EDITION 2.0

START
1. Extract ALL files in the ZIP into a folder on your Windows 10/11 64-bit PC.
2. Open MedLedger.exe inside that folder. Keep the accompanying files together.
3. No internet, account or Node.js installation is needed for normal use.

FIRST USE
Open Settings and enter your hotel/clinic name. Choose 58 mm or 80 mm paper.
Add Employees using their name and unique clock ID (leading zeros are retained).
Add each medicine batch with its strength, batch, expiry, unit and opening stock.
Use Issue medicine, select the employee and medicine, enter quantity, optional
clinician-provided directions and dispensing staff name, then confirm.
Stock is deducted on confirmation, before printing. Reprint from the register;
do not create a second dispensing record just to print again.

THERMAL PRINTING
Install your printer's Windows driver. Open a saved slip, click Print slip,
select your thermal printer and matching paper width, and use 100% scale.
The dispenser's typed name and space for a handwritten signature are printed.
Physical printer output has not been verified on your printer.

LOCAL RECORDS
The SQLite database is stored at:
%APPDATA%\MedLedger Local\data\clinic.sqlite
Use Settings > Open data folder to find it. Data is separate from the app folder.
Records are specific to this Windows user account. Version 1.4 optionally syncs
with other Windows PCs, including offline use. See OFFLINE-SYNC-SETUP.md.
The previously created online site is separate; its data is not imported.
There is no separate staff login or database encryption. Protect the Windows
account and restrict access to the computer and backup files.

BACKUPS
An automatic daily snapshot is made at startup or before the first save that day.
Snapshots remain in the data\backups folder; they are not automatically deleted.
Use Settings > Export backup after work and save a copy to a separate drive.
CSV exports are reports, not full backups.
In an unpaired clinic, Restore backup replaces current records after confirmation
and first saves a before-restore recovery snapshot. Restore is blocked on paired
PCs to protect shared history; use the recovery steps in OFFLINE-SYNC-SETUP.md. Only MedLedger Local backup JSON is accepted.
Do not use a shared/network database folder or cloud-sync a live SQLite database.
To move an unpaired clinic to another PC, export and restore a backup. To add
an offline-sync PC, join the same group instead of restoring a snapshot.

VALIDATION AND LIMITS
Persistence, stock deduction, rejection of expired/insufficient stock, atomic
multi-item issues and backup/restore were tested with temporary test records.
The app bundle was checked with the matching Electron runtime on Linux.
Windows execution and physical thermal printing still require a local test.
The package is a portable folder containing an EXE, not a setup installer.
Do not ignore a security alert from Windows; use your hotel's IT review process.

CORRECTIONS
Saved dispensing slips are retained unchanged. This version does not implement
returns or voids. Employee/medicine corrections and reasoned stock adjustments
are available in the Inventory and Employees views. Verify entries before saving.
Dispensing staff names are operator-entered, not authenticated digital signatures.

VERSION 1.1 UPDATE
Android local-network entry and backup-folder snapshots are now available in
Settings. See SETUP-ANDROID-AND-DRIVE.md. Android connects to a running Windows PC over its local network. Windows 1.4
offline sync is configured separately, as described in OFFLINE-SYNC-SETUP.md.

VERSION 1.2
Employees > Import employees from Excel supports .xlsx/.xls and column mapping.
Reports & trends provides daily, weekly, monthly and custom reports.
Android adds an existing-medicine dropdown to Add medicine batch and full reports.
Read UPDATE-1.2.md for update steps and details.

VERSION 1.3
Use Employees or Inventory > Correct on Windows. On Android choose Correct employee or Correct medicine batch. Select the record, edit the fields and give a reason. Stock adjustments appear in Stock movements. Saved slips retain their original details.
Use the employee and medicine search controls in Issue medicine. In Add medicine batch, type the medicine name on Windows or tap Search medicine by name on Android.
Open Activity log on either device. Search by operator, clock ID, medicine, Windows hostname or Android device identifier. Times are in Pakistan time. For a shared PC, set Current operator in the header at shift change. The default is the signed-in Windows account. The account is recorded separately even when a different operator is entered. Android asks for the operator on each save and records the model, app installation ID and connection address. The entered operator name is self-reported. The log covers additions, receipt of stock, dispensing, corrections and imports starting with this update. Restoring a backup restores the activity history contained in that snapshot.
Update both apps before using the new features. Export a backup first and extract the entire Windows package. Install the APK over your existing Android app. Restart the local connection and pair with the current code.

VERSION 1.4
Offline sync between Windows desktops on different networks is available in
Settings. Use the same encrypted exchange folder through Google Drive for desktop.
Read OFFLINE-SYNC-SETUP.md before pairing. Android 1.3.1 remains compatible.

VERSION 1.5 — APPEARANCE
Open Settings > Appearance to choose Light, Dark or Follow Windows, and one of
seven fonts. Changes apply immediately and persist for this Windows account.
These preferences do not sync to another PC. Thermal slips remain black on white.
See APPEARANCE.md.

VERSION 1.6
Searchable staff dropdowns are available when issuing or receiving medicines.
Windows and Android now offer Black mode and font sizes from 85% to 150%.
Read UPDATE-1.6.md for settings locations and update instructions.

VERSION 2.0
Docker server live/offline synchronization is available in Settings.
Both Windows and Android retain local records and pending changes.
Read REALTIME-SYNC-SETUP.md before migrating, pairing or recovering devices.
