# Development backlog
## P0 — baseline and regression protection
- [ ] Build existing project on Windows; capture errors and fix them. Verify output executable and exit codes in BUILD.bat.
- [ ] Add frontend type checking and tests; audit Rust command argument mapping, errors, persistence, path handling and Tauri permissions.
- [ ] Test all existing Settings controls, profile isolation, manual detection/import, icon cache, launch, official website, restart persistence. Compare against REQUIREMENTS.md; restore missing options including Forest/Dark themes, DPI and Start/Desktop detection if absent.
- [ ] Implement atomic config writes and backup/recovery; avoid data loss on malformed config. Verify cache behavior and custom icon changes.
## P1 — requested expansion
- [x] Automatically scale icon label text to fit the available space, with controls in Settings.
- [x] Add an icon label style setting with options for plain text, a border around the label, a line above the label, or no text.
- [ ] Optional Windows startup registration with disable/unregister.
- [ ] Active-process monitoring, opt-in and manual refresh by default.
- [ ] System tray and configurable minimize/close behavior.
- [ ] Global hotkeys with conflict handling and opt-in registration.
- [ ] Drag-and-drop ordering, persistent per profile/category.
- [ ] Custom backgrounds and theme import/export.
- [ ] Config backup/restore with validation and confirmation.
## P2 — proposed ideas (not yet approved individually)
- [ ] Category manager with custom icons, colors and order; keyboard navigation; compact/list/grid views; launch working directory; portable relative paths; duplicate detection and broken-link report.
- [ ] Live settings preview, per-section reset, undo, exportable theme presets and accessibility checks.
