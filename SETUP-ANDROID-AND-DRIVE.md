# MedLedger 1.1 — Android companion and local-network desktop update

## Update Windows first

1. In your existing Windows app, export a backup, then close the app.
2. Extract the updated Windows ZIP into a NEW folder. Keep all its files together.
3. Run the new MedLedger.exe under the SAME Windows account. It uses the existing
   `%APPDATA%\MedLedger Local\data\clinic.sqlite` database; do not move that database.
4. Check your records, then open Settings. The online website is not involved.

## Connect the Android app

1. Install `MedLedger-Android.apk` on Android 8.0 or later. Android 10 is supported.
   This is a privately distributed APK, not a Play Store release.
2. Connect phone and PC to the same trusted clinic/hotel staff LAN. Guest Wi-Fi
   commonly isolates devices; use an IT-approved network that allows PC access.
3. On the desktop, Settings → Android · local network: choose the PC's private
   IPv4 address and click Enable Android connection.
4. If Windows Firewall asks, allow MedLedger only on the Private network profile.
   Ask IT for inbound TCP 19087 restricted to the local subnet if needed. Do not
   disable the firewall, enable a Public profile rule or forward this port online.
5. Copy the long pairing code into the Android app and tap Connect securely.
   The code contains a secret access key and the exact server certificate
   fingerprint. Transfer it privately; it grants read/write clinic access.
6. Add employees, medicine batches, received stock or dispense medicines on the
   phone. The PC database is updated directly. The Windows view refreshes on changes.
7. Print the saved slip from the Windows Dispensing register. There is no direct
   Android Bluetooth/USB thermal-print feature in this version.

The PC must stay awake with MedLedger open. Internet is not needed for LAN entry.
There is no offline entry queue: if a submission cannot be confirmed, the Android
app keeps that ONE encrypted pending request and offers a safe retry with the same
request ID. Never re-enter the same issue manually while its status is uncertain.
If the phone shows a pending request after restart, use Retry pending submission.

Stopping the connection revokes the code and closes active connections. The server
starts disabled each time the desktop app opens. Enable it and pair again after
restart or after restore. All paired phones share the current pairing code;
revocation affects all of them. Staff names are typed, not individual staff logins.
Only employees, medicine batches, receiving stock and dispensing can be written
from Android. Settings, restore and backup remain desktop-only.

TLS encrypts the connection. The native Android client checks the SHA-256
certificate fingerprint against the pairing code; it does not ask you to ignore
browser certificate warnings. Connection credentials and an unresolved submission
are encrypted with Android Keystore. Normal catalogue/history data is held in
memory. Android OS backup is disabled for the app. The desktop database and JSON
backups are not encrypted by MedLedger.

## Back up to Google Drive

Do not sync the live SQLite database, its -wal/-shm files, or the entire data folder.
Use complete exported JSON snapshots instead.

1. Install Google Drive for desktop on Windows and sign in to the appropriate
   hotel-approved account.
2. Create a dedicated local folder such as `Documents\MedLedger-Drive-Backups`.
3. In Google Drive for desktop, open Settings → Preferences → folders from your
   computer → Add folder, select that folder and enable Sync with Google Drive.
   Alternatively choose a dedicated folder inside your existing My Drive folder.
4. In MedLedger Settings → Google Drive / backup folder → Choose backup folder,
   select that SAME folder and click Back up now.
5. Check that a timestamped MedLedger-....json file exists. Wait for Google Drive
   to finish syncing and check that the file appears in Drive online.

While MedLedger is open, it writes a snapshot shortly after a successful change,
every 15 minutes, and when the app closes normally. Those are local snapshot writes;
Drive for desktop performs the uploads when connected. MedLedger cannot verify
Google's upload status. The Settings screen shows the last local snapshot time and
any write error. Snapshots are not automatically deleted: monitor space and retain
an appropriate set of older backups. Without internet, snapshots wait locally for
Drive to sync. Do not share the folder publicly; it contains employee medical records.

For manual backup using the original app, Settings → Export backup can save a JSON
file directly into that same synced folder. No Google API keys are needed.

## Restore / move to another computer

Download a complete JSON backup from Drive, open MedLedger on the target PC, and
choose Settings → Restore backup. A pre-restore copy is saved automatically on that
PC. Restore replaces the PC's records; it does not merge. Existing Android pairing
is stopped on restore, so re-enable it and pair again. Test restore periodically
on a separate Windows account or test computer, not over your active records.

## Verification and current limits

- Seven automated tests passed for stock rules, persistence, atomic issues,
  network authentication, rejected browser origins, duplicate-request protection,
  request persistence, certificate fingerprint and restorable folder backups.
- Android source compiled against SDK 35; APK signature verification passed.
- Windows launch, Android installation/use on a physical phone, and thermal
  printer output still need an end-to-end test on your hardware.
- No staff roles, per-phone revoke list, internet remote access, Drive API/OAuth
  integration, background service after app exit, or two-way cloud database sync.

## Source and rebuild

Desktop: Node.js 24 → `npm ci` → `npm test` → `npm run build` → `npm start`.
Run `npm run package:win` on Windows for the portable EXE folder.
`lan.cjs` is bundled into `lan-bundle.cjs` during build; include that file and
`folder-backup.cjs` when packaging. Preserve the bundle's third-party license notice.

Android: Java source lives under android/app/src/main/java. Use Python 3, a JDK
17+ and Android SDK Platform 35 / Build Tools 35.0.0. Set ANDROID_SDK_ROOT and run
`python android/build-apk.py`. Increment manifest versionCode before distributing
an update. The separate MedLedger-Android-Signing-Files.zip contains the private signing key
and password for the delivered APK. Extract its signing folder into android/
before rebuilding an update. Keep that signing archive private. Reuse the key so
updates can install over the existing Android app. If you build without those
files, the script generates a new key; that APK cannot update the installed app.
