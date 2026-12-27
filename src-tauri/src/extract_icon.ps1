$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing

function Get-ExecutableIcon([string]$Path) {
    Add-Type -ReferencedAssemblies System.Drawing -TypeDefinition @'
using System;
using System.Drawing;
using System.Runtime.InteropServices;

public static class LauncherIconResources
{
    private delegate bool ResourceCallback(IntPtr module, IntPtr type, IntPtr name, IntPtr context);
    private static readonly IntPtr IconGroup = new IntPtr(14);
    private static readonly IntPtr IconImage = new IntPtr(3);

    [DllImport("kernel32.dll", CharSet = CharSet.Unicode)]
    private static extern IntPtr LoadLibraryEx(string path, IntPtr file, uint flags);
    [DllImport("kernel32.dll")]
    private static extern bool FreeLibrary(IntPtr module);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode)]
    private static extern bool EnumResourceNames(IntPtr module, IntPtr type, ResourceCallback callback, IntPtr context);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode)]
    private static extern IntPtr FindResource(IntPtr module, IntPtr name, IntPtr type);
    [DllImport("kernel32.dll")]
    private static extern uint SizeofResource(IntPtr module, IntPtr resource);
    [DllImport("kernel32.dll")]
    private static extern IntPtr LoadResource(IntPtr module, IntPtr resource);
    [DllImport("kernel32.dll")]
    private static extern IntPtr LockResource(IntPtr resource);
    [DllImport("user32.dll")]
    private static extern int LookupIconIdFromDirectoryEx(IntPtr group, bool icon, int width, int height, uint flags);
    [DllImport("user32.dll")]
    private static extern IntPtr CreateIconFromResourceEx(IntPtr bits, uint size, bool icon, uint version, int width, int height, uint flags);
    [DllImport("user32.dll")]
    private static extern bool DestroyIcon(IntPtr icon);

    public static Bitmap Read(string path)
    {
        // Map resources only. The executable and its dependencies are never run.
        const uint loadAsDataFile = 0x02;
        const uint loadAsImageResource = 0x20;
        IntPtr module = LoadLibraryEx(path, IntPtr.Zero, loadAsDataFile | loadAsImageResource);
        if (module == IntPtr.Zero) return null;
        try
        {
            IntPtr group = IntPtr.Zero;
            EnumResourceNames(module, IconGroup, (handle, type, name, context) =>
            {
                group = FindResource(handle, name, type);
                return group == IntPtr.Zero;
            }, IntPtr.Zero);
            if (group == IntPtr.Zero) return null;

            uint groupSize = SizeofResource(module, group);
            IntPtr groupBits = LockResource(LoadResource(module, group));
            if (groupBits == IntPtr.Zero || groupSize < 6) return null;
            int frameCount = (ushort)Marshal.ReadInt16(groupBits, 4);
            if (frameCount == 0 || groupSize < 6 + frameCount * 14) return null;
            int id = LookupIconIdFromDirectoryEx(groupBits, true, 256, 256, 0);
            if (id == 0) return null;
            IntPtr resource = FindResource(module, new IntPtr(id), IconImage);
            if (resource == IntPtr.Zero) return null;
            IntPtr bits = LockResource(LoadResource(module, resource));
            if (bits == IntPtr.Zero) return null;

            // Zero dimensions preserve the actual size of the selected frame.
            IntPtr icon = CreateIconFromResourceEx(bits, SizeofResource(module, resource), true, 0x00030000, 0, 0, 0);
            if (icon == IntPtr.Zero) return null;
            try
            {
                using (Icon image = Icon.FromHandle(icon)) return image.ToBitmap();
            }
            finally { DestroyIcon(icon); }
        }
        finally { FreeLibrary(module); }
    }
}
'@
    [LauncherIconResources]::Read($Path)
}

$image = $null
$temporary = $env:GHOST_DEST + '.' + [Guid]::NewGuid().ToString('N') + '.tmp'
try {
    if ($env:GHOST_CUSTOM) {
        $image = [Drawing.Image]::FromFile($env:GHOST_CUSTOM)
    } else {
        $path = $env:GHOST_PATH
        if ([IO.Path]::GetExtension($path) -ieq '.lnk') {
            $shell = New-Object -ComObject WScript.Shell
            $path = $shell.CreateShortcut($path).TargetPath
        }
        if ([IO.Path]::GetExtension($path) -ieq '.exe') {
            try { $image = Get-ExecutableIcon ([IO.Path]::GetFullPath($path)) }
            catch { Write-Verbose $_ }
        }
        if ($null -eq $image) {
            $icon = [Drawing.Icon]::ExtractAssociatedIcon($path)
            if ($null -eq $icon) { throw "No associated icon found." }
            try { $image = $icon.ToBitmap() } finally { $icon.Dispose() }
        }
    }
    $image.Save($temporary, [Drawing.Imaging.ImageFormat]::Png)
    if ([IO.File]::Exists($env:GHOST_DEST)) {
        [IO.File]::Replace($temporary, $env:GHOST_DEST, [NullString]::Value)
    } else {
        [IO.File]::Move($temporary, $env:GHOST_DEST)
    }
} finally {
    if ($null -ne $image) { $image.Dispose() }
    [IO.File]::Delete($temporary)
}
