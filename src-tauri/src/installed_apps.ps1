$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false)

$shortcuts = @(foreach ($folder in @('Programs', 'CommonPrograms')) {
    $path = [Environment]::GetFolderPath($folder)
    if ($path -and (Test-Path -LiteralPath $path -PathType Container)) {
        Get-ChildItem -LiteralPath $path -Filter '*.lnk' -File -Recurse -ErrorAction SilentlyContinue |
            ForEach-Object { $_.FullName }
    }
})
$packages = @(if (Get-Command Get-StartApps -ErrorAction SilentlyContinue) {
    Get-StartApps | Where-Object { $_.AppID -like '*!*' } |
        ForEach-Object { @{ name = $_.Name; id = $_.AppID } }
})
@{ shortcuts = $shortcuts; packages = $packages } | ConvertTo-Json -Depth 3 -Compress
