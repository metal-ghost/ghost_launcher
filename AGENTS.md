# ghost_launcher — permanent development instructions
Read REQUIREMENTS.md, PROJECT_HISTORY.md and TODO.md before editing. Work on this Tauri 2 / Rust / React / TypeScript project, not the legacy WPF or Python implementations. English UI; discuss work with the user in Romanian unless requested otherwise.
- Inspect the existing implementation and establish a baseline before changing it. Preserve all working features and settings; do not replace the UI with a reduced prototype.
- Keep portable ghost_launcher.ini and icon cache beside the executable. Never silently overwrite or migrate user data; back up before migration and preserve unknown settings. No AppData storage or automatic application scanning/icon extraction.
- Keep official website links explicit, never infer or open search results. Validate paths and URLs; avoid shell injection. No hidden network requests or telemetry.
- Use small, reviewable changes and Git checkpoints when available. Do not commit personal config, caches or build outputs. Do not publish remotely without approval.
- Run frontend checks, Rust checks and Windows release build where supported. Test existing and new features, including persistence after restart. Report actual results and untested items; never claim a successful build without evidence.
- Provide clear download links and exact setup instructions when dependencies are missing. Produce publish/ghost_launcher.exe using BUILD.bat. Keep the existing logo and name.
