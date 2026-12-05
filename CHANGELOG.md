# Changelog

All notable changes to ZStartup are documented here. The project follows [Semantic Versioning](https://semver.org/).

## [0.2.1] — 2026-12-05

Bug fixes for the Startup folder, deleting entries and Restart as Admin.

### Fixed
- A `Disabled` folder inside the Startup folder no longer opens in Explorer at every sign-in. ZStartup 0.1.0 created it when you disabled a Startup folder entry. ZStartup now moves those entries back into the Startup folder, keeps them switched off the same way Task Manager does and then removes the folder. Entries in the all-users Startup folder need ZStartup to run as Administrator once for this. ([#3](https://github.com/TheHolyOneZ/ZStartup/issues/3))
- Deleting an entry now shows an **Undo** button in the toast for 5.5 seconds. The undo was described before but the button was missing. Deleting from the right-click menu works the same way.
- Deleting two entries within 5.5 seconds only deleted the second one, and the first came back after the next refresh.
- An entry deleted right before closing the window is now really deleted instead of coming back next time.
- Switching a RunOnce entry off and on again, or deleting it after switching it off, did nothing or showed an error until the list was refreshed.
- Saying No to the Windows admin prompt after **Restart as Admin** closed ZStartup. It now stays open. The restart also failed when the install path contained an apostrophe, for example in the Windows user name.
- The list no longer flashes "Loading" and jumps back to the top every time the window gets focus.

## [0.2.0] — 2026-11-26

### Added
- **Microsoft Store / MSIX apps** (WhatsApp, Phone Link, Windows Terminal, Xbox, …) are now listed with an **App** badge and can be enabled or disabled. ([#1](https://github.com/TheHolyOneZ/ZStartup/issues/1))
- **32-bit programs** registered under `HKLM\SOFTWARE\WOW6432Node\…\Run` and `RunOnce` (e.g. iTunes Helper, Apple Mobile Device Process). ([#1](https://github.com/TheHolyOneZ/ZStartup/issues/1))
- New **Apps** filter in the sidebar.
- Every file in the startup folders is listed, not only `.lnk` shortcuts.
- Hovering the warning icon of a broken entry explains what is missing and whether it is safe to remove. ([#2](https://github.com/TheHolyOneZ/ZStartup/issues/2))

### Changed
- Enabling / disabling now uses Windows' own `StartupApproved` switch — the same one Task Manager and *Settings → Apps → Startup* use. ZStartup and Task Manager now always show the same state. Entries disabled by older ZStartup versions are still recognised and are moved back when re-enabled.
- Registry values keep their original type (`REG_EXPAND_SZ` stays `REG_EXPAND_SZ`) when toggled.
- New entries containing `%VARIABLES%` are saved as `REG_EXPAND_SZ` so Windows expands them at startup.
- Loading entries no longer blocks the window.
- Clearer error message when an action needs Administrator rights.

### Fixed
- Entries using environment variables such as `%windir%\system32\SecurityHealthSystray.exe` were wrongly marked as **Broken**. ([#2](https://github.com/TheHolyOneZ/ZStartup/issues/2))
- Unquoted paths with spaces (`C:\Program Files\…\app.exe -arg`) and bare program names (`rundll32.exe …`) were wrongly marked as **Broken**.
- Startup folder shortcuts showed a truncated target such as `C:\` or `C:\Users\` instead of the full path.
- Shortcuts without a resolvable target (e.g. MSI advertised shortcuts) are no longer flagged as broken.
- Context menu left an `Escape` key listener behind every time it was opened.

## [0.1.0] — 2026-04-09

### Added
- Initial release: HKCU / HKLM `Run` and `RunOnce` keys and user / system startup folders in one table.
- Enable / disable, delete with 5.5-second undo, add new entries.
- Search, sorting and filters by source, scope and status.
- Administrator detection with one-click restart as Administrator.
