MedLedger 2.1 update: read SHARED-ACCOUNTS-SETUP.md first. Shared logins replace free-text operator names and legacy phone entry. Earlier release details below apply only where not superseded.

# MedLedger Web 2.0 — Docker server

Run the hotel medicine inventory and dispensing app on your own Docker server. Open it in a Windows, Android or other modern browser. Version 2.0 Windows and Android native apps can also pair with this server, retain local data and synchronize after offline use. Read REALTIME-SYNC-SETUP.md for the upgrade sequence.

Included: employees and Excel import; medicine batches and stock; corrections and activity log; employee/medicine/staff search; dispensing and reprinting 58/80 mm slips; daily/weekly/monthly/custom reports and trends; CSV exports; Light/Dark/Black/System themes, fonts and font sizes; JSON backup export and initial migration import.

## Quick start (Linux / Proxmox VM or LXC with Docker already installed)

Extract `MedLedger-Docker.zip`, open its folder, then:

```sh
cp .env.example .env
nano .env
```

Set a **unique password of at least 16 characters**, replacing `CHANGE-ME-BEFORE-STARTING`. For example, generate one using `openssl rand -hex 24` on your server and paste it into `.env`. Do not use a password from these instructions. Keep `.env` private.

- `MEDLEDGER_USERNAME`: defaults to `admin`.
- `MEDLEDGER_PASSWORD`: required; startup rejects the example placeholder.
- `BIND_IP`: defaults to `127.0.0.1` (accessible only on the Docker host). To reach it from hotel PCs/phones, set the server’s LAN IP, or `0.0.0.0` if intentionally publishing on all host interfaces. Restrict the port to your trusted network.
- `WEB_PORT`: defaults to `8080`; change it if already occupied.
- `PUBLIC_URL`: leave empty for direct LAN HTTP access. For an HTTPS reverse proxy, set the exact public origin, e.g. `https://clinic.example.com`.

Start:

```sh
docker compose up -d --build
docker compose ps
docker compose logs --tail=100 medledger
```

Open `http://SERVER-LAN-IP:8080` (or `http://localhost:8080` on the host with the default bind address) and sign in using `.env` credentials. For example, if the host is `192.168.1.50`, the URL is `http://192.168.1.50:8080` after setting `BIND_IP` appropriately.

The build downloads Node/npm dependencies and requires internet. Normal use needs connectivity to the server but not internet. The Dockerfile builds the web UI, runs API tests and copies only the web runtime into the final image; Electron is not run in the container. Node’s built-in SQLite is used, without a separate database container.

## Dockge

1. Create a new stack directory in the stacks location configured for your Dockge installation, e.g. `/opt/stacks/medledger` if that is your configured location.
2. Copy the **entire extracted package** into that directory, so `Dockerfile`, `compose.yaml`, `package.json`, `ui/`, and `web/` are together. Pasting Compose alone is insufficient because this stack builds local source.
3. Create/edit `.env` there, including the password and host bind IP. Have Dockge scan/rescan its stacks and open `medledger`.
4. Build and start it. Access the host URL as above. A stack may appear under the fixed Compose project name `medledger-server`.

There is no published registry image to pull. `medledger-web:2.0.0` is the local image built from this package.

## HTTPS and access

A login is required. The initial release has **one shared clinic administrator account**, not separate staff accounts or roles. Anyone with the credentials can view records, enter/correct data and download backups. Set the Current operator field for the activity log; that name is self-reported. Logs also record the signed-in account, browser installation ID and the connection address (a reverse proxy’s address when used).

HTTP does not encrypt passwords or medical records. For routine use, place the service behind your existing HTTPS reverse proxy or a trusted encrypted VPN. Forward the proxy to container `medledger:8080` when it shares the Compose network, or the published host port if applicable. Serve at the domain root `/`, not a subpath. Set `PUBLIC_URL` to the external HTTPS origin. The service then uses Secure session cookies and validates write requests against that origin. A mismatched origin produces a visible error. Restart after changing environment variables.

The default host port is loopback-only. Do not expose port 8080 directly to the public internet. Sessions expire after 12 hours and are invalidated on server restart. Changing the environment password and recreating the container invalidates old sessions. Cookies are HttpOnly and SameSite=Strict; mutating requests require the same origin and a custom header. Repeated failed login requests are limited per connection IP.

## Data and backups

The Compose named volume `medledger-server_medledger-data` stores `/data/clinic.sqlite`, WAL files and daily JSON snapshots under `/data/backups`. Data survives container recreation and normal `docker compose down` / `up`. **Do not run `docker compose down -v` or delete the volume** unless intentionally deleting the clinic data.

The app makes a daily snapshot on startup / before the first save of that day. These snapshots are on the same volume; they do not protect against loss of the host or volume. Download backups regularly using **Settings → Download backup**, and keep a copy on another device or in a restricted Google Drive folder. Downloaded JSON contains readable employee medicine records. Google Drive backup here is an exported file managed by you/your existing sync software, not automatic Drive API upload. A paired deployment also needs consistent backups of the full server volume to preserve the sync journal and device authorizations.

Do not cloud-sync the live SQLite file. For an additional whole-volume backup, stop the service first so the database and journal files are consistent, then copy/archive the entire volume using your host backup tools. Verify that your Proxmox backup includes the storage holding this Docker volume; container backup alone may not include separately mounted storage.

## Move your existing Windows records

1. Finish/reconcile offline synchronization between Windows desktops. Resolve all stock or edit conflicts and make an export from the reconciled clinic.
2. In Windows, **Settings → Export backup**. Transfer that JSON to the computer where you open the web app.
3. On a **new, empty** Docker clinic, open **Settings → Import backup into empty clinic** and choose the file. Review records after importing.
4. Choose which system is authoritative going forward. The web server does **not** join the Windows encrypted-folder offline-sync group. Entries made later in the old desktop apps will not appear on this server automatically.

Migration keeps employee IDs, clock IDs, medicines, dispensing slips, stock movements and activity history. It does not import desktop sync keys or appearance settings. Backups with unresolved sync conflicts, duplicate clock IDs or negative stock must be reconciled before migration.

## Recovery of an existing server

Browser import refuses to replace a non-empty clinic or an initialized server sync group. **For paired deployments, use the full-volume recovery guidance in REALTIME-SYNC-SETUP.md. The fresh-project JSON fallback below creates a different clinic and is not an automatic recovery path for already-paired devices.** This prevents another user’s concurrent entries being overwritten.

For disaster recovery, stop the existing server and preserve its volume first. Create a **separate Compose project with a fresh data volume**, for example:

```sh
docker compose stop medledger
docker compose -p medledger-recovery up -d --build
```

The second command creates `medledger-recovery_medledger-data`, while retaining the original volume. The original service must remain stopped because the published port is reused. Sign in to the fresh instance and import the selected JSON backup. Verify all records before directing staff to the recovered clinic. Always use `-p medledger-recovery` when managing that recovery instance, and do not start the original instance on the same port. You can instead restore a stopped whole-volume backup using your host tools.

## Browsers and printing

Open the same URL on both Windows desktops and Android phones. Connected browsers and native apps receive live SSE notifications, with periodic checks as a fallback. The browser must be connected to the server to save; **this web edition has no disconnected data entry or offline browser synchronization**.

If a save response is lost, the current tab retains a pending request. Open **Settings → Pending entry → Retry same entry**. The server stores request identifiers, so retrying the same entry does not issue stock twice, including after a restart. Do not close the tab or re-enter an uncertain issue before checking the register. A different tab cannot recover that tab’s pending request automatically.

Windows and Android version 2.0 can now connect from Settings → Docker server · live & offline sync. Older clients use the legacy desktop pairing protocol. Initial pairing requires internet/LAN connectivity; native apps then support offline entry. See REALTIME-SYNC-SETUP.md.

Print from a Windows browser with your thermal printer driver installed. Choose the saved slip, matching 58/80 mm paper, 100% scale, and disable browser headers/footers. The browser opens the print dialog; no silent USB/Bluetooth printing is included. Android browser printing depends on the phone’s available print services. Appearance preferences stay in each browser and do not change thermal output.

## Maintenance and development

Keep `.env` and the data volume when updating source:

```sh
docker compose up -d --build
docker compose logs --tail=100 medledger
```

Use one application replica against this SQLite volume. Do not share the live volume between multiple server instances. History is read as a full ledger, suitable for a small clinic rather than a large multi-site deployment. Uploaded backups are limited to 100 MB; normal JSON writes to 12 MB. The service runs as a non-root user with a read-only container filesystem; only `/data` and temporary storage are writable.

Complete editable source is included. To run without Docker using Node.js 24:

```sh
npm ci --ignore-scripts
node web/build.cjs
# Set DATA_DIR to a writable local directory and MEDLEDGER_PASSWORD before starting.
node web/server.cjs
```

Development tests: `node --test web/test.cjs`. The original desktop tests can run with `npm test`; rebuild `lan-bundle.cjs` first using `node build.cjs` after changing LAN code.

Validation performed: the web UI was built; API tests verified login/logout, origin rejection, protected records, two-session stock sharing, persisted request deduplication across restart, backup export and safe initial import. The environment used to create this package has no Docker engine, so the actual image build/container launch was not run here. Physical browser/printer output still requires testing on your hardware. Docker runs the API and central synchronization tests again during image build. The Android bundle test is run with the complete source, where the packaged assets are present.

Docker references:
- https://docs.docker.com/compose/gettingstarted/
- https://docs.docker.com/engine/storage/volumes/
