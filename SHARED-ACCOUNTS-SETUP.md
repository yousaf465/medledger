# MedLedger 2.1 — shared staff accounts

Version 2.1 adds shared username/password accounts for Docker web, Windows and
Android. Docker is the account authority. The sign-in screen and access checks
replace the free-text Current operator field. Dispensed by / Received by are
filled from the signed-in account's display name and cannot be changed in the
entry form. Activity records include the username. Existing slips are unchanged.

## Update your running Dockge server first

Use your Docker server address, for example http://SERVER-LAN-IP:8085.

1. Finish synchronization on existing devices. In particular resolve any pending
   submission in the old Android desktop-pairing screen before installing 2.1.
2. Export a JSON backup and take a consistent backup/snapshot of the stopped
   server's full data volume. The full volume preserves device identities,
   synchronization history, and (after this update) accounts and signing keys.
3. Upload/extract the new MedLedger-Docker.zip. Copy its files into
   /opt/stacks/medledger-server, replacing old source files, but KEEP your
   existing compose.yaml and .env. Do not use cp -n for the source update:
   that would retain the old application code.
4. In Dockge's Compose editor change only the image tag to:
   image: medledger-web:2.1.0
   Keep build: ., your existing port mapping 8085:8080, and the same named volume.
5. From the Docker LXC console:
   cd /opt/stacks/medledger-server
   docker compose build
   docker compose up -d --no-build --pull never
   docker compose logs --tail=50 medledger
6. Sign out of the web app, refresh, then sign in with your existing Docker
   administrator username and password. Account tables migrate automatically;
   you do not re-import or replace the clinic database.
7. In Settings > Shared user accounts, edit the administrator's display name
   and add staff accounts.

Never run docker compose down -v or create a different data volume during update.

## Create staff users

Sign in online as an administrator on the web app or updated native app.
Open Settings > Shared user accounts > Add user.
Enter:
- Username: 3–50 letters, numbers, dots, underscores or hyphens (stored lowercase).
- Display name: the staff member's name as it should appear on the thermal slip.
- Password: 12–256 characters.
- Role: Staff or Administrator.
- Account enabled: checked.

Staff can work with clinic records, stock, reports and exports. Administrators
also manage accounts and device authorization. These are not fine-grained
clinical permissions or patient-by-patient access restrictions.

Use Edit / reset password to change display names, roles, enabled status or
passwords. Leave the password blank to retain it. Usernames are stable.
Accounts are disabled, not deleted, so historical records remain attributable.
Changing a profile or password invalidates that user's current sign-ins after
clients hear about the change; the user must sign in online again.

The administrator configured in Docker .env is the recovery account. It cannot
be disabled or demoted through the app. Its password remains controlled by
MEDLEDGER_PASSWORD: edit .env and recreate the container. Keep its username
unchanged to avoid unintentionally creating another recovery administrator.
Set a real display name for this account in the user editor.

## Windows update

Close MedLedger. Extract the complete new Windows ZIP to a new folder and run
MedLedger.exe under the SAME Windows account as before. Do not delete app data.
A device already paired to Docker keeps its clinic and pairing.
Sign in with the shared username/password. A fresh device must first be paired
by an administrator using the Docker URL and credentials.
If a never-paired Windows clinic has existing records, export/migrate them before
pairing. The connection screen includes Export existing Windows records.

## Android update

Install the new APK OVER the previous app; do not uninstall or clear storage.
The signing certificate and package ID match the previous releases.
Android version: 2.1.0, versionCode 7.
Your existing pairing and queued journal remain. First sign-in for each account
on each phone needs a connection to Docker.

The older desktop-pairing Android screen and Windows legacy phone entry are
disabled in 2.1 so they cannot bypass staff sign-in. Resolve old pending
submissions BEFORE upgrading. All active devices should be upgraded to 2.1.
Keep the old package and device data if a legacy recovery is needed.

## Offline sign-in and attribution

After an online sign-in, that user may choose Sign in offline on that same
device for seven days. Online sign-in renews this window. Reopening the app
requires sign-in; passwords are not saved in plaintext. Local verifiers are
salted PBKDF2-SHA256 (210,000 iterations). Android caches use its Keystore-backed
encrypted preferences; Windows caches live in the private application database.
Server password hashes use salted scrypt.

If online sign-in cannot reach the server, choose Sign in offline explicitly.
Online authentication rejection does not silently fall back to an old password.
Five failed local attempts cause a one-minute local delay.
Account creation, administration and password resets require online access.
Live sync still runs while the app is open, and queued entries survive sign-out.

Disabled accounts or changed passwords cannot be communicated to a disconnected
device immediately. Its previous offline access can remain usable until its
seven-day authorization expires. Once it reconnects, account metadata invalidates
stale cached access. Previously saved offline entries are preserved and synced,
including entries made before the device learned that the account was disabled.
The seven-day limit uses the device clock; devices and OS accounts must be trusted.

For upgraded devices, events contain a server-signed, device-bound account proof.
Docker checks receipt and activity names against that proof. After a device first
uses shared login, newly uploaded unsigned entries from that device are rejected.
Before enabling that requirement, online login flushes its old outgoing queue.
Never roll back an upgraded device to an older client.

Devices that have never used 2.1 shared login retain legacy compatibility to avoid
stranding queued 2.0 entries. Update them all, or revoke unused pairings in
Docker Settings > Paired devices. This is not protection against an attacker
with full access to the device's OS, application files or system clock.

## Backups and validation

JSON record exports do NOT contain the user account database, passwords, cached
offline credentials, session tokens or server signing key. Back up the full
stopped server data volume to recover accounts and pairings. Do not cloud-sync
the live SQLite database. Local clinic records themselves remain unencrypted;
use OS disk encryption and protect device access.

Automated tests cover account creation, staff access restrictions, profile/password
changes, revoked sessions, offline cache persistence and expiry, dispenser name
enforcement through Windows IPC, packaged Android bridge sign-in, signed offline
events, tampering rejection, repeat delivery and preserved dispensing history.
The APK compiles and its signature is verified against the prior release.
Physical Windows/Android UI, printing and this release's live Docker deployment
still need testing on your equipment.
