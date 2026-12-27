# ghost_launcher Disk Cleanup (PowerShell 5.1 compatible)
# Categories mirror optimizerDuck DiskCleanupService.GetCleanupItems().
# No cleanup runs unless an explicit selection is supplied from the UI.
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false)
$principal = New-Object Security.Principal.WindowsPrincipal([Security.Principal.WindowsIdentity]::GetCurrent())
$elevated = $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
$preview = $env:GHOST_PREVIEW -eq 'true'
$ids = @('TempFiles','SystemTemp','WindowsUpdate','Prefetch','Thumbnails','RecycleBin','ErrorReports','OldWindowsInstallation')
$requested = @()
if (-not $preview) {
    if ([string]::IsNullOrWhiteSpace($env:GHOST_CLEANUP_IDS)) { throw 'No cleanup items selected' }
    # Windows PowerShell 5.1 emits the parsed array as a single pipeline object.
    # Assignment to string[] keeps each category as a separate element.
    [string[]]$requested = ConvertFrom-Json -InputObject $env:GHOST_CLEANUP_IDS
    if ($requested.Count -eq 0) { throw 'No cleanup items selected' }
    foreach ($id in $requested) { if ($ids -cnotcontains [string]$id) { throw "Unknown cleanup category: $id" } }
}
$windows = [Environment]::GetFolderPath('Windows')
$local = [Environment]::GetFolderPath('LocalApplicationData')
$driveRoot = [IO.Path]::GetPathRoot($windows)
$dotnetTemp = [IO.Path]::GetFullPath([IO.Path]::Combine([IO.Path]::GetTempPath(), '.net')).TrimEnd('\') + '\'
$specs = @(
    @{id='TempFiles';name='User temporary files';description='Temporary files belonging to the current user';path=[IO.Path]::GetTempPath();risk='Low'},
    @{id='SystemTemp';name='System temporary files';description='Windows\\Temp; administrator rights may be necessary';path=[IO.Path]::Combine($windows,'Temp');risk='Moderate'},
    @{id='WindowsUpdate';name='Windows Update downloads';description='Downloaded Windows Update cache (not installed updates)';path=[IO.Path]::Combine($windows,'SoftwareDistribution','Download');risk='Moderate'},
    @{id='Prefetch';name='Prefetch';description='Windows application prefetch data; Windows recreates it';path=[IO.Path]::Combine($windows,'Prefetch');risk='Moderate'},
    @{id='Thumbnails';name='Thumbnail cache';description='Explorer thumbcache_* files only';path=[IO.Path]::Combine($local,'Microsoft','Windows','Explorer');risk='Low'},
    @{id='RecycleBin';name='Recycle Bin';description='Empties the Windows Recycle Bin for all drives';path='';risk='High'},
    @{id='ErrorReports';name='Crash dumps';description='Application crash dump files in LocalAppData\\CrashDumps';path=[IO.Path]::Combine($local,'CrashDumps');risk='Low'},
    @{id='OldWindowsInstallation';name='Previous Windows installation';description='Windows.old may contain files from a previous installation';path=[IO.Path]::Combine($driveRoot,'Windows.old');risk='High'}
)
# Use Windows shell APIs rather than traversing protected $Recycle.Bin directly.
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class GhostRecycleBin {
    [StructLayout(LayoutKind.Sequential)]
    public struct QueryInfo { public uint cbSize; public long i64Size; public long i64NumItems; }
    [DllImport("shell32.dll", CharSet=CharSet.Unicode)]
    public static extern int SHQueryRecycleBin(string path, ref QueryInfo info);
    [DllImport("shell32.dll", CharSet=CharSet.Unicode)]
    public static extern int SHEmptyRecycleBin(IntPtr owner, string path, uint flags);
}
'@
function RecycleTotals {
    $q = New-Object GhostRecycleBin+QueryInfo
    $q.cbSize = [Runtime.InteropServices.Marshal]::SizeOf([type][GhostRecycleBin+QueryInfo])
    $hr = [GhostRecycleBin]::SHQueryRecycleBin($null, [ref]$q)
    if ($hr -lt 0) { [Runtime.InteropServices.Marshal]::ThrowExceptionForHR($hr) }
    return @{sizeBytes=[long]$q.i64Size;fileCount=[long]$q.i64NumItems}
}
function RecordCleanupError($status, $exception) {
    $exception = $exception.GetBaseException()
    $status.failed++
    $code = $exception.HResult -band 0xffff
    if ($exception -is [UnauthorizedAccessException] -or $code -eq 5) { $status.accessDenied++ }
    elseif ($code -eq 32 -or $code -eq 33) { $status.inUse++ }
    elseif (!$status.error) { $status.error = $exception.Message }
}
function EnumerateTargetFiles([string]$target,[string]$id,$status,$directories) {
    $stack = New-Object 'System.Collections.Generic.Stack[string]'
    $stack.Push($target)
    while ($stack.Count -gt 0) {
        $current = $stack.Pop()
        try {
            $di = New-Object System.IO.DirectoryInfo($current)
            if (-not $di.Exists -or (($di.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0)) { continue }
            foreach ($file in $di.EnumerateFiles()) {
                try {
                    if (($file.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0) { continue }
                    if ($id -eq 'Thumbnails' -and !$file.Name.StartsWith('thumbcache_',[StringComparison]::OrdinalIgnoreCase)) { continue }
                    $full = $file.FullName
                    if ($id -eq 'TempFiles' -and $full.StartsWith($dotnetTemp,[StringComparison]::OrdinalIgnoreCase)) { continue }
                    $file
                } catch { RecordCleanupError $status $_.Exception }
            }
            if ($id -ne 'Thumbnails') {
                foreach ($sub in $di.EnumerateDirectories()) {
                    try {
                        if (($sub.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0) { continue }
                        if ($id -eq 'TempFiles' -and ($sub.FullName.TrimEnd('\') + '\').StartsWith($dotnetTemp,[StringComparison]::OrdinalIgnoreCase)) { continue }
                        $stack.Push($sub.FullName)
                        $directories.Add($sub.FullName)
                    } catch { RecordCleanupError $status $_.Exception }
                }
            }
        } catch { RecordCleanupError $status $_.Exception }
    }
}
function AssertSafeTarget([string]$target) {
    $root = [IO.Path]::GetPathRoot($target)
    if ($root.StartsWith('\\') -or $target.TrimEnd('\') -eq $root.TrimEnd('\')) {
        throw 'Cleanup requires a local directory below the drive root.'
    }
    for ($dir = New-Object IO.DirectoryInfo($target); $null -ne $dir; $dir = $dir.Parent) {
        if (([IO.File]::GetAttributes($dir.FullName) -band [IO.FileAttributes]::ReparsePoint) -ne 0) {
            throw 'Cleanup does not follow redirected directories or junctions.'
        }
    }
}
$results = New-Object 'System.Collections.Generic.List[object]'
foreach ($spec in $specs) {
    $id = [string]$spec.id
    $target = [string]$spec.path
    $count = [long]0; $bytes = [long]0; $removed = [long]0
    $status = @{failed=0;accessDenied=0;inUse=0;error=''}
    $available = $true
    $didClean = (-not $preview -and $requested -ccontains $id)
    if (-not $preview -and -not $didClean) { continue }
    try {
        if ($id -eq 'RecycleBin') {
            $metrics = RecycleTotals
            $bytes = [long]$metrics.sizeBytes; $count = [long]$metrics.fileCount
            if ($didClean -and $count -gt 0) {
                $hr = [GhostRecycleBin]::SHEmptyRecycleBin([IntPtr]::Zero,$null,[uint32]7)
                if ($hr -lt 0) { [Runtime.InteropServices.Marshal]::ThrowExceptionForHR($hr) }
                $remaining = RecycleTotals
                $removed = [Math]::Max(0, $count - $remaining.fileCount)
                $status.failed = [Math]::Max(0, $count - $removed)
            }
        } else {
            $target = [IO.Path]::GetFullPath($target)
            AssertSafeTarget $target
            $directories = New-Object 'System.Collections.Generic.List[string]'
            $files = @(EnumerateTargetFiles $target $id $status $directories)
            foreach ($file in $files) {
                try { $bytes += [long]$file.Length; $count++ } catch { RecordCleanupError $status $_.Exception }
            }
            if ($didClean) {
                foreach ($file in $files) {
                    try {
                        if (([IO.File]::GetAttributes($file.FullName) -band [IO.FileAttributes]::ReparsePoint) -ne 0) { continue }
                        AssertSafeTarget $file.DirectoryName
                        $file.Delete()
                        $removed++
                    } catch { RecordCleanupError $status $_.Exception }
                }
                foreach ($directory in ($directories | Sort-Object { $_.Length } -Descending)) {
                    try {
                        AssertSafeTarget $directory
                        [IO.Directory]::Delete($directory, $false)
                    } catch { if (($_.Exception.GetBaseException().HResult -band 0xffff) -ne 145) { RecordCleanupError $status $_.Exception } }
                }
            }
        }
    } catch {
        $cause = $_.Exception.GetBaseException()
        if ($cause -is [IO.FileNotFoundException] -or $cause -is [IO.DirectoryNotFoundException]) { $available = $false }
        else { RecordCleanupError $status $cause }
    }
    $results.Add(@{id=$id;name=$spec.name;description=$spec.description;directory=$target;risk=$spec.risk;available=$available;fileCount=$count;sizeBytes=$bytes;removed=$removed;failed=$status.failed;accessDenied=$status.accessDenied;inUse=$status.inUse;error=$status.error;cleaned=$didClean})
}
@{preview=$preview;isAdministrator=$elevated;categories=@($results.ToArray());selected=@($requested)} | ConvertTo-Json -Depth 6 -Compress
