# MedLedger 1.6 — staff search, font size and Black mode

Update Windows and Android to use all the features below.

## Staff dropdowns

In **Issue medicine → Dispensed by**, **Add medicine batch → Received by**, and **Receive stock → Received by**, type any part of a staff name. Choose the correct match from the dropdown, or enter a new full name.

Suggestions combine registered employee names with staff names in recorded dispensing and stock history. Repeated names differing only by case are combined. This is a convenience list, not a staff login or an authenticated signature. A partial name remains what you typed until you select a full name; check the name before saving.

The Android list comes from the connected Windows PC. With an older desktop it falls back to employees and recent dispensing names. Refresh the phone after entries made elsewhere. Windows offline sync carries staff names as part of the recorded entries; no separate staff directory is created.

## Themes and size

Windows: **Settings → Appearance**. Android: **Appearance** on the home screen or pairing screen, then **Apply appearance**.

Choose Light, Dark, **Black (OLED)**, or Follow Windows / Follow Android. Black mode uses a pure black main background with contrasting controls. Font sizes are **85%, 100%, 115%, 130%, 150%**. Android also respects the operating system font scale. Windows retains its seven font-family choices; Android uses the system font family.

Preferences are saved locally for the Windows account or Android installation, and do not synchronize between devices. Appearance on Android is available before pairing. Windows thermal slips keep their fixed font size and black text on white paper.

## Updating

1. Export a Windows backup and close MedLedger. Extract the whole updated Windows ZIP into a new folder, then launch MedLedger.exe under the same Windows account.
2. Install the new Android APK over the existing app. It has the same signing identity and a higher version code. Do not uninstall first: uninstalling removes the pairing details and any pending submission.
3. Restart the Windows local-network connection and pair the Android app with the current code if required. Check pending submissions before creating new entries.

Android 8.0 or later is supported, including Android 10. Desktop offline sync remains supported; Android entries still require a live connection to the local Windows PC.

Validation: Windows build and 27 functional tests passed; theme/size persistence and staff-name deduplication checked. Android Java compiled, APK signatures verified and signing certificate matched the previous release. Physical Windows/Android UI rendering and thermal printing still need testing on your devices.
