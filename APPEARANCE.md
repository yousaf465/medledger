# MedLedger 1.6 — themes and fonts

Close MedLedger, extract the entire updated Windows ZIP into a new folder, and open MedLedger.exe under the same Windows account. Your clinic database and existing sync configuration stay in their application-data folder.

Open **Settings → Appearance**:

- **Light:** light surfaces with green accents.
- **Black (OLED):** pure black main background with contrasting controls.
- **Dark:** dark surfaces, lighter text and contrasting status labels.
- **Follow Windows:** follows the system’s light/dark preference, including changes while the app is open.
- **App font:** Segoe UI, Arial, Calibri, Verdana, Tahoma, Georgia or Courier New.

Font size can be set to 85%, 100%, 115%, 130%, or 150%.

Changes apply immediately; no Save button is needed. The preview shows sample names, clock IDs and numbers. Fonts are loaded from your PC, so there are no font downloads; a standard fallback is used if the selected font is unavailable.

Preferences are saved in `%APPDATA%\MedLedger Local\data\appearance.json`, separately for each Windows account. They survive application restarts and updates. They are not exchanged through offline sync and are not included in clinic JSON backups. Each desktop operator can therefore choose a different theme and font.

The app font changes the interface, including forms, tables, reports and settings. Receipt previews and thermal output retain their fixed-width font and black text on white paper, regardless of the selected theme.

Android 1.6 adds Black/Dark/Light/System themes and font sizes from its Appearance screen. Font-family selection remains Windows-only. See UPDATE-1.6.md.

Validation: the UI build completed without warnings; all 21 theme/font combinations passed persistence checks, invalid values were rejected, and corrupt preference files fell back to defaults. The 27 existing functional tests passed. Native Windows visual rendering and physical printing still need verification on the intended PC and printer.
