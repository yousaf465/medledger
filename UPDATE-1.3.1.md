# MedLedger 1.3.1 — automatic search selection

In Issue medicine on Windows and Android:

- Typing an exact Clock ID automatically selects that employee. Leading zeros
  remain significant: 0012 and 12 are different IDs.
- Partial employee names and partial Clock IDs are supported. A single matching
  employee is selected automatically. Exact Clock IDs take priority over partial
  matches such as 0012 versus 00123.
- Typing an exact medicine name selects it when it identifies one available batch.
  Partial medicine names also select automatically when only one batch matches.
- Multiple matching employees, strengths or batches stay in the dropdown for
  manual selection. Duplicate medicine names never silently choose a batch.
- Matching ignores letter case and surrounding spaces. Empty, ambiguous or
  unmatched search text clears any previous selection. Manual dropdown selection
  remains available.
- Android now has inline search fields in the issue form, including each medicine
  row, instead of needing a separate search dialog.

Update Windows: export a backup, close the app, extract the updated ZIP into a new
folder, and run MedLedger.exe under the same Windows account. Existing data stays
in the same application-data folder.

Update Android: install the new APK over the existing app; do not uninstall first.
It is signed with the same certificate and has a higher version code (4).

Validation: Windows UI built, 15 Node tests passed, 11 Android matching assertions
passed, Android source compiled, and APK signature verified. Physical-device UI
and printer tests were not performed in this environment.
