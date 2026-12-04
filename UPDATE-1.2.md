# MedLedger 1.2 — employee import and dispensing reports

## Update Windows and Android
1. In the current Windows app, use Settings → Export backup.
2. Close MedLedger. Extract the full updated Windows ZIP to a new folder, then run MedLedger.exe from that folder. Keep every DLL and resource folder together.
3. The existing database remains in `%APPDATA%\MedLedger Local\data`; it is not stored inside the program folder. This release keeps the existing database format.
4. Install the updated Android APK over the existing app. It uses the original signing key and package name. Do not uninstall the old app first.
5. Start the Windows app and enable its Android connection. Pair the phone again using the new code after restarting the PC app. Both apps must be updated to use reports.

## Import employees from Excel (Windows)
Open **Employees**, then scroll to **Import employees from Excel**.
- Download the Excel template or use an existing `.xlsx` / `.xls` workbook.
- Put column headings in the first row. Select a worksheet and map **Clock ID**, **Employee name**, and optional **Department**.
- Format Clock ID cells as Text before entering IDs, so `00123` stays `00123`. Existing formatted leading zeros are also read as displayed. Zeros already lost in Excel cannot be recovered automatically.
- Review the first 10 rows and the new/existing/invalid counts.
- Choose **Skip existing employees** (default) or **Update name and department** for matching Clock IDs. Updating an absent/blank department clears that employee's department.
- Correct duplicate Clock IDs or missing names in Excel before proceeding. Clock IDs match without regard to letter case.
- Click **Import employees**. The import is one transaction: invalid rows cause no partial import. Maximum 20,000 rows per worksheet and 10 MB per file.

Example:

| Clock ID | Employee Name | Department |
| --- | --- | --- |
| 00123 | Example Employee | Housekeeping |

The import never deletes employees or changes historical dispensing slips. Refresh records on Android to load newly imported employees. Import is performed on Windows; Android reads the same local database over the paired network connection.

## Android medicine dropdown
**Add medicine batch** now starts with **Choose existing medicine or add new**. Choosing an existing medicine fills its name, strength and unit. Enter the new batch, expiry, quantity and receiving staff. Select **New medicine** to type a new medicine. Unit also has a dropdown.
For an existing batch, use **Inventory / receive stock**. The **Issue medicine** screen retains its medicine-batch dropdown and stock/expiry checks.

## Daily, weekly and monthly records — both apps
Open **Reports & trends**. Choose a period and a date within it, or enter a custom inclusive date range.
- Daily: selected Pakistan calendar day.
- Weekly: Monday through Sunday containing the selected date.
- Monthly: complete calendar month containing the selected date.
- Custom: From / Through dates, both included. Maximum ten years per report.
- Search by medicine, employee, Clock ID, department, slip or dispensing staff. A match includes the whole slip and all its items.
- View 50 dispensing slips per page; Android reports include older records beyond its separate Recent dispensing screen.
- Windows: export all matching report rows as CSV, or open a slip to print.

## Trends
Both apps show dispensing visits over time, grouped daily, weekly or monthly, including periods with zero visits. Totals show dispensing slips and distinct employees. Medicine usage lists quantities separately by name, strength and unit, combining batches of the same medicine. Tablets, bottles and other different units are not added together.
Trend bars measure slips, not doses. Weeks/months partially inside a custom date range count only the selected dates. Android displays the latest 120 chart periods for responsiveness; choose weekly/monthly grouping for longer ranges. Report totals and records still include the full selected range.

## Validation and limitations
Backend tests cover transactional employee import, skip/update behavior, historic slips, leading-zero Excel IDs, Pakistan midnight boundaries, leap months, weekly boundaries, pagination, separate medicine units and authenticated LAN reports. Physical Windows installation, Android device UI, thermal printing and LAN pairing still need checking on your devices. No real employee or patient data is bundled.

Release checks: all 11 backend tests passed. The production Windows UI bundle passed DOM integration checks for Excel import, monthly reports and slip opening. Browser rendering could not be checked in this runtime. Android compilation and APK v2/v3 signature verification passed using the original key.
