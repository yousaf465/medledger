MedLedger 2.1 update: read SHARED-ACCOUNTS-SETUP.md first. Shared logins replace free-text operator names and legacy phone entry. Earlier release details below apply only where not superseded.

# MedLedger 2.0 — Windows + Android + Docker

All three use one shared clinic history. Windows and Android keep complete local records and an outgoing change queue. Docker coordinates the shared history and serves the browser interface. Native apps save locally first, then send changes immediately when connected. Server-sent events notify connected apps of new changes. A periodic retry also runs every 15 seconds in the native apps.

## Upgrade in this order

1. Export your existing records and preserve your current app data. Reconcile any old Windows folder-sync conflicts first. Do not uninstall Android or delete its app data.
2. Update the Docker package, retaining the existing `.env` and persistent data volume. Run `docker compose up -d --build`. Use the same server URL as before. Do not run `down -v`.
3. If Docker is empty and your records are on Windows, import a reconciled Windows JSON backup in the Docker browser interface **before pairing any native device**. If Docker already has the correct clinic, keep that database.
4. Close Windows MedLedger, extract the entire new Windows ZIP into a new folder and run MedLedger.exe under the same Windows account.
5. Install the new Android APK over the existing app. The package ID and signing certificate are unchanged. Android versionCode is 6; versionName is 2.0.0.
6. Update every device that will use the server to version 2.0. Do not open a paired local database with an older Windows build: older builds do not track the server upload queue.

## Connect Windows

Open **Settings → Docker server · live & offline sync**. Enter the Docker server URL, username and password, then **Connect & download clinic**.

The first connection requires either an empty local clinic or local records identical to the server snapshot. This allows a Windows clinic whose reconciled backup was just imported into Docker to join without duplicating records. If the records differ, pairing stops and leaves local records intact. Reconcile/export those records first, or use a new Windows account with an empty local clinic. Independent databases are not guessed or automatically combined.

A successful connection switches that Windows account to Docker synchronization. Its previous encrypted-folder exchange is no longer used. A pre-pairing JSON snapshot is kept locally. The previous Windows LAN Android endpoint can still accept entries; those entries enter the same server-bound queue on Windows.

## Connect Android

The updated app opens a packaged, responsive clinic interface. Open **Settings → Docker server · live & offline sync**, enter the same server URL and credentials, and connect once while online.

The app downloads the clinic and saves its journal in a private Android SQLite database. After successful pairing, employees, stock, dispensing, corrections and reports work without a connection. Use the Current operator field to identify who is entering records. Appearance preferences are local; prior Android theme/size preferences are used when possible.

If the older Android app has an unresolved submission, pairing to Docker is blocked. In Settings, choose **Open previous desktop-pairing app**, reconnect to the original Windows PC and confirm/resolve that pending entry first. The old screen remains available for this recovery and for legacy LAN use. Its old pending request is never silently discarded.

Use an up-to-date Android System WebView. Android 8+ is supported; this package compiles for Android 8–15 APIs. Actual device testing is still required, especially for Android WebView file pickers and printing.

## What happens offline

- A successful Save means the entry is committed on that device, not necessarily received by the server yet.
- The status strip shows the live connection and number of changes awaiting confirmation. Settings shows the last successful synchronization and any error.
- Offline entries keep unique IDs. Retrying delivery cannot reapply the same event or deduct stock twice.
- On reconnect, queued events upload automatically. The server and other devices merge them with their own history, then download missing events.
- Native apps retain their queue across app/device restarts. Keep the app open while waiting for synchronization to complete.
- Android live updates are intended for foreground use. There is no always-running background service; Android may suspend background work. Opening/resuming the app reconnects and retries.
- The browser-only Docker interface still needs a server connection to save. Offline entry is provided by the Windows application and Android APK.

First-time pairing cannot work offline: the device needs the initial clinic snapshot and authorization.

## Conflicts and stock

Offline devices cannot know what another disconnected device just issued. Global over-issuing cannot be prevented while devices are disconnected.

All dispensing slips are retained, including their original employee, medicine and dispenser details. For example, two devices starting with 10 tablets and separately issuing 6 each will merge to **−2**, with both slips preserved. Further dispensing of that batch is blocked. Count physical stock and correct Inventory with a reason.

Open **Settings → Shared clinic conflict review** on Windows, Android or the Docker browser:

- Choose a value for concurrent edits to the same field.
- Review concurrent stock counts and movements, make any necessary physical-count correction, then acknowledge the review.
- Correct duplicate Clock IDs or duplicate opening stock through Employees/Inventory.

Conflict resolutions are journaled and synchronized too. Print/reprint the existing slip; do not create another issue just to print it.

## Server address and live connections

Use the server origin only, without a path: e.g. `https://clinic.example.com` or `http://192.168.1.50:8080`.

Native clients require HTTPS outside private LAN addresses. Standard certificate verification is enabled; self-signed certificates are not silently trusted. For different networks, use a valid HTTPS reverse proxy or your approved private network/VPN. The apps do not open ports, configure a VPN or bypass firewalls for you.

For a reverse proxy, preserve streaming for `/sync/live` and `/api/live`: disable response buffering and use a read timeout longer than the 15-second heartbeat (for example 60 seconds). For Nginx, relevant directives are `proxy_buffering off;` and `proxy_read_timeout 60s;`. Keep Docker’s `PUBLIC_URL` set to the external origin for browser writes. Native requests use their paired device tokens.

## Device authorization

Initial pairing uses the configured Docker administrator credentials. The server issues a separate device token, stored in Android Keystore-backed encrypted preferences and in the Windows private application-data configuration. The server stores only a hash of each token. Local clinic databases themselves are not encrypted by this release; protect device accounts and storage.

Docker **Settings → Paired devices** lists authorized native clients and allows revocation. Revocation stops further synchronization; it does not erase records already held offline. An administrator can reauthorize the same device with the same server URL, retaining its local queue. Changing the server password alone does not revoke already-issued native tokens.

The server still has one shared administrator login, not separate role-based staff accounts. Operator/dispenser names are self-reported; the device identity is attached to uploaded changes.

## Backup and recovery

Keep regular JSON record exports plus a stopped-server backup of the **whole Docker data volume**, including SQLite, its journal, sync history and device authorization table. JSON exports preserve clinical records but do not preserve device pairing, server history cursors or outgoing queues.

Do not replace an active paired server with an older JSON snapshot or a new empty clinic at the same URL. Native clients detect a different group or a history cursor moving backwards and stop synchronization, keeping local records. Recover the original consistent server volume and verify it before resuming work. If an older backup is all that remains, retain every device’s data and reconcile their later entries before establishing a new group. This release does not provide automatic reconstruction of a lost server from arbitrary device copies.

Do not uninstall Android, clear app storage, clone an active device’s database to another simultaneously used device, or delete Windows application data while changes are pending. A record saved only on a lost device and never uploaded or backed up cannot be recovered elsewhere.

Once server pairing has begun, ordinary backup import/restore is blocked for that sync database, even if it contains no medicines yet. Perform initial migration before pairing.

## Implementation and validation

The shared model and event replay code are used by Windows, Docker and the packaged Android JavaScript bundle. Android commits its complete replica document atomically in private SQLite before acknowledging a local save. The UI and scripts are packaged in the APK; the Android app does not download its interface from the Docker server. External WebView navigation is blocked. Network requests use native Android HTTP/TLS with credentials protected by Android Keystore.

Automated tests cover independent offline dispensing, negative-stock reconciliation, duplicate delivery, serialized/reloaded Android queues, server restarts, token/device checks, concurrent edit resolution, SSE notifications, automatic Windows reception, and the actual packaged Android JavaScript bridge with a simulated native persistence adapter. The existing clinic tests also pass.

These are code-level integration tests. Docker engine/container launch, native Windows UI, Android SQLite/WebView behavior on a physical phone, real network changes, and physical printing have not been tested in this build environment. Test with sample records on separate test instances before using real clinic data.

For large clinics: replication currently retains the full history on each device and replays it when merging. Transfers are paginated, but individual request/response limits still apply. There is no history compaction tool or multi-server replication in this release.
