# Technical handoff — 2026-11-27
This is a reconstructed project history from the conversation, not a verbatim transcript.
1. Python/Qt launcher iterations through 4.3; then C# WPF .NET 8 for Windows.
2. WPF added portable configuration, manual discovery, profiles, custom icons and visual settings. Branding changed to ghost_launcher with phoenix logo. A method named Icon hid Window.Icon (CS1656/CS0108); fixed by renaming the method GetAppIcon.
3. WPF Anker Edition introduced custom chrome, dark red theme and hover animations.
4. Tauri 1.0 port adopted Rust/React/TypeScript. Some settings and startup/process monitoring were lost. Tauri config format differs from WPF.
5. Tauri 2.0 restored many appearance/layout/behavior controls and added favorites, launch counters, last-launch sorting and card edit. User wants maximum customization without regressions.
## Current source baseline
This package contains the original Tauri 2.0 source files unchanged. Frontend src/main.tsx and src/style.css; backend src-tauri/src/main.rs. Backend commands load/save/pick/scan/launch/website/icon. config.ini contains a JSON data= line. Icon cache is .cache/icons. BUILD.bat installs npm dependencies and builds no-bundle Windows executable. Existing source uses PowerShell for launch/icon extraction. Windows compilation and UI have not been verified in this handoff. Inspect actual source rather than treating historical claims as test results.
