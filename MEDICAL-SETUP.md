# Employee health and monthly sampling — MedLedger 2.2

Upgrade Docker first, then install the matching Windows EXE and Android APK from
[Releases](https://github.com/yousaf465/medledger/releases/latest). Keep existing
application data and the Docker volume. The Android package uses the same signing
certificate as 2.1 and installs as an update. Synchronize pending entries before
upgrading where possible; never uninstall or clear an app containing unsent data.

## Hiring and medical profiles

1. Add/import employees as usual. Open **Employees → Medical profile**, or search
   **Medical profiles** by clock ID or part of a name.
2. Record the hiring date and active/inactive employment status in the profile.
3. Choose **Start hiring checklist**. The defaults are **CBC, LFT, RFTs, Hep B,
   Hep C, HIV and CXR**. Administrators can add/remove tests in **Medical settings**;
   one test per line. Existing checklists keep their original tests.
4. Use **Add lab / CXR report** to select a hiring test, enter the examination date
   and result, and attach a PDF, JPEG or PNG scan (maximum **5 MB per file**).
   Use a scanner or phone document-scanning app to create the file first. More
   pages and corrected reports can be added as separate entries; originals remain.
5. When every hiring test has a result, a **Clinician** or **Administrator** account
   can review them and choose **Review & issue fitness**. Record the decision,
   any restrictions, registration number, designation and optional expiry date.
   The review checkbox confirms examination and review of the hiring results.
6. Open the certificate and **Print / save PDF · A4**. The clinician name comes from
   the signed-in account. Add a handwritten signature and stamp to finalize the
   printed certificate. Clinical decisions are entered by the clinician; the app
   does not interpret test results or automatically certify fitness.

The profile also lists previous fitness decisions, sampling rounds and medicine
issues. The overview lists employees who still need a checklist or fitness
assessment. Lab reports are available to signed-in clinic users with access to the
shared records; issue accounts only to staff authorized to view those records.

## Monthly sampling

- Open **Monthly sampling**, choose **Blood sampling**, **Hand and nail sampling**
  or **Urine drug screening**, and draw the current month's list. Dates use
  Pakistan time. Previous months remain available for viewing.
- Each type has an **independent random rotation**. Monthly counts default to **5
  per type** and can be changed in **Medical profiles → Medical settings**.
- Draws run on the Docker server while connected. This makes simultaneous requests
  from different devices use a single saved list. Lists cannot be redrawn, and
  there is only one list per type per month.
- Employees are selected without replacement within a rotation. If fewer than the
  target remain, that month's list stops at the remaining employees; it does not
  fill the list with repeats. A new rotation starts in a later month only after
  outstanding collections are completed for active employees.
- **Record collection** confirms the sample was actually collected. Missing or
  delayed employees stay pending and appear in **Outstanding collections**. New
  hires join the unselected pool; inactive employees are excluded. Correct any
  duplicate clock IDs before drawing a list.
- Attach reports from the employee's profile and link them to their sampling
  month. Collection and report arrival are separate steps: a laboratory result
  may arrive after the sample has been collected.

Monthly draws are manual. The app does not send reminders or run a scheduler.
Counts and test names are administrative configuration, not a recommended
screening protocol. Urine drug-screen panels are entered by the clinic.

## Offline use and scanned files

Windows and Android keep medical records and downloaded scans locally. Results,
collection confirmations, profile updates and fitness decisions can be entered
while disconnected within the existing seven-day offline account session.
Creating a shared monthly list needs an online sign-in and Docker connection.
The Docker browser interface needs a connection, as before.

Scans are stored separately from the event journal in private SQLite storage,
identified and verified by SHA-256. Records synchronize first; file bytes upload
and download automatically afterward. A report entered on another disconnected
device cannot be opened until that device uploads it and this device downloads it.
The sync status reports a missing download; reconnect to complete it. Android sync
runs while the app is open, as in 2.1.

Exports now include the medical history and locally available scans. The
`missingFiles` list identifies referenced scans absent on the exporting device.
For a complete backup, finish synchronization and export from Docker, or back up
the **entire stopped Docker /data directory**. JSON import supports up to 500 MB;
use stopped-server data backups for larger clinics. Backups can be copied to your
existing Google Drive backup destination. Do not sync the live SQLite file via
Drive. Older backups without medical records still import normally.

Upgrade all clients to 2.2 to use medical features. Older clients can continue
normal inventory entry but cannot display or export the new medical records or
scans reliably. Medical entries retain their account and device attribution;
scans and clinical results are never included in the public source repository.
