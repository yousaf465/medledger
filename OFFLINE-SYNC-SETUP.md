# MedLedger 1.4 — two Windows desktops, including offline work

Both desktops keep their own local SQLite database. They exchange **encrypted, immutable change files** through a folder that Google Drive for desktop synchronizes. They can be on different networks and do not need to be switched on at the same time. Neither PC is a permanent server.

This release adds Windows offline synchronization. Your existing Android 1.3.1 app still connects to a running PC on its local network. Entries saved from Android become that PC’s shared changes. Android itself does not gain disconnected data entry in this release.

## Update both desktops

1. In the old app, export a backup. Close MedLedger.
2. Extract **all** of MedLedger-Local-Windows.zip into a new folder on each PC. Run MedLedger.exe from that folder. Do not copy only the EXE.
3. Existing records remain in `%APPDATA%\MedLedger Local\data`, separate from the application folder.
4. After starting a sync group, use version **1.4 or later on every paired PC**. Do not open that database with an older version: older builds cannot journal changes.

## PC 1 — start with your existing clinic

1. Install and sign into Google Drive for desktop using your approved clinic account. Restrict access to clinic staff. On PC 2 use the same account or an appropriately shared folder.
2. Create a new, empty folder named **MedLedger-Sync** within the Drive folder. This must be a dedicated folder, separate from the live MedLedger data and backup folders.
3. For reliable offline use, mirror My Drive where available, or mark the exchange folder **Available offline**. Wait for its files to finish downloading on each PC before initial pairing.
4. Open **Settings → Two Windows PCs · offline sync → Start sync group**. Choose that empty folder. Do this on PC 1 only.
5. Click **Show pairing code**. Send it privately to the authorized operator of PC 2 and retain a secure recovery copy. It includes the encryption key, so anyone with that code and exchange files can read the clinic records. Do not store it in the exchange folder.
6. Allow Google Drive to upload the new `group-….mlsync` file.

## PC 2 — join that same clinic

1. Wait until the exchange folder and group file are downloaded by Google Drive on PC 2.
2. In MedLedger, open **Settings → Two Windows PCs · offline sync**.
3. Paste PC 1’s pairing code and click **Join existing sync group**. Select the local copy of that same shared folder. Do not start another group.
4. Joining is allowed only into an **empty clinic**. Existing records on PC 2 are never overwritten or merged automatically. If PC 2 already has independent records, preserve/export them and use a separate Windows account for the shared clinic. Review any independent dispensing records before making a fresh entry; do not re-enter the same historical issue twice.
5. Verify that employees, medicines, stock and existing receipts agree on both PCs before recording new issues. Use **Check sync now** on both after Drive finishes its initial transfer.

## Working offline and reconnecting

- Use MedLedger normally: employees, stock, dispensing slips, corrections, reports and printing work without internet.
- Changes are committed to the local SQLite journal in the same transaction as the record. If the exchange folder is unavailable, saving still works. The app retries file exchange every 15 seconds while it is open. Unsynchronized changes survive app restarts.
- Once online, leave Google Drive running. Open MedLedger on each PC to import delivered changes. They do not have to be open simultaneously.
- **Last folder check** means MedLedger read/wrote the local exchange folder. It does not mean Google Drive uploaded those files or the other PC received them. Check Drive’s status and compare records on both PCs when confirming completion.
- Arrival order does not matter. A change waits until its earlier dependencies arrive. Duplicate files and retries do not apply the same stock movement twice.
- Keep the entire exchange history. Do not edit, rename, prune or delete `.mlsync` files. A working PC may republish missing files from its local journal; this is intentional.
- If the folder moves, use **Locate moved exchange folder**. Select an existing copy of the same group.
- Manual transfer also works: copy all missing `.mlsync` files into the other PC’s exchange folder, retaining files on both sides, then check sync. Do not replace the database or delete destination files.

## Stock and conflicting changes

An offline PC cannot know that the other PC has just dispensed the same stock. This system **cannot prevent global over-issuing while both PCs are disconnected**. Check physical availability; consider separate named medicine stock records for separate stores. Record each physical receipt of stock once, on one PC; do not enter it independently on both.

All dispensing slips and stock movements are retained. For example, if both PCs start with 10 tablets and independently issue 7 and 6, the merged balance is **−3**, with both slips preserved. A negative batch cannot be dispensed again. Count stock and use **Inventory → Correct**, with a reason, to reconcile the record.

The app displays a banner when review is needed. Open **Settings → Conflict review**:

- Concurrent edits to the same employee/medicine/settings field retain both proposals. Choose **Keep current value** or **Use proposed value**. The decision is recorded in Activity log and synchronized.
- A stock-count adjustment made concurrently with another stock movement is flagged. Check physical stock, make any necessary Inventory correction, then acknowledge the count review.
- Duplicate employee Clock IDs from independent additions remain visible. Correct the Clock ID; historical slips retain their original employee details.
- Identical medicine/batch records with positive stock are flagged for possible duplicate opening quantities. Verify and correct any duplicate stock with a reason. The app does not guess whether two receipts of stock describe the same physical delivery.
- Ordinary stock receipts and dispensing quantities add together. A later correction applies a quantity difference, not an unconditional replacement of the other PC’s balance.

New shared-clinic slips use a UUID-based RX number, so separate offline PCs cannot reuse a sequential slip number. Older slip numbers are unchanged. Reprint the saved slip rather than creating another issue.

## Backups and recovery

The exchange folder is for replication, not a substitute for backups. Continue exporting snapshots to a **separate backup folder**. JSON backups contain readable employee medicine records; `.mlsync` exchange files use AES-256-GCM encryption. The local database and pairing key remain accessible to the signed-in Windows account; this release adds no staff authentication or encryption of the local database.

Ordinary backup restore is blocked on a paired PC: rolling back just one database could silently lose or replay shared history. To replace a lost PC, install on a new/empty Windows account, download the complete exchange folder, and join with the saved pairing code. This gives the replacement a new device identity. Do not clone a live data folder to make another simultaneously active PC.

For recovery from damage on the same PC, preserve the original data folder first. A closed-app copy of that whole folder preserves its database/journal/key; it is sensitive and must stay private. Do not run two copies of that recovered identity simultaneously.

Snapshot JSON exports preserve merged records and receipts but **do not contain the sync journal or pairing key**. Restoring a snapshot into a fresh standalone clinic is an archival/recovery fallback. Start a new group for that recovered clinic if needed; do not use that snapshot to roll back or rejoin the original group. Changes saved only on a lost PC and never transferred or backed up cannot be recovered from the other PC.

## Setup limits and validation

- Google Drive account setup, file transfer status and folder permissions are managed by Google Drive for desktop. MedLedger does not log into Drive or directly upload files to its API.
- Both databases remain local. The previously published web app is a separate system and is not included in this sync group.
- Shared changes are authenticated using the pairing key; every paired operator is trusted with the shared clinic. There is no per-user role system or remote revocation in this release. To revoke access, remove Drive access and establish a new restricted group from a reconciled copy.
- The implementation replays retained changes to converge. Large, long-running histories can take longer; no pruning/compaction tool is provided. Use backups and retain the history.
- Automated tests cover offline concurrent dispensing, negative balances, edit conflicts and resolution, out-of-order files, duplicate delivery, restart recovery, wrong keys/altered files, non-empty join protection, and Android retry deduplication.
- Windows execution, your actual Google Drive transfer across two PCs, and physical thermal output have not been tested in this build environment. First verify with test records under separate Windows test accounts.

Google’s offline-file guidance: https://support.google.com/drive/answer/2375012
