@echo off
cd /d "%~dp0"
where npm >nul 2>nul || (echo Install Node.js LTS first. & pause & exit /b 1)
where cargo >nul 2>nul || (echo Install Rust and Microsoft C++ Build Tools first. & pause & exit /b 1)
rem Skip the reinstall when node_modules is already there; delete the
rem node_modules folder to force a clean npm ci after dependency changes.
if exist node_modules\@tauri-apps\cli\package.json (
  echo Using existing node_modules
) else (
  call npm ci --no-audit --no-fund || (pause & exit /b 1)
)
call npm run check || (pause & exit /b 1)
call npm test || (pause & exit /b 1)
call npm run tauri -- build --no-bundle || (pause & exit /b 1)
if not exist publish mkdir publish
copy /y src-tauri\target\release\ghost_launcher.exe publish\ghost_launcher.exe || (pause & exit /b 1)
echo Build complete: publish\ghost_launcher.exe
pause
