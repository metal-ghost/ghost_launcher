$ErrorActionPreference = 'Stop'
try {
    $uri = [Uri]$env:GHOST_SITE_URL
    if ($uri.Scheme -notin @('http','https')) { exit 1 }
    $request = [System.Net.HttpWebRequest]::Create($uri)
    $request.Timeout = 6000
    $request.ReadWriteTimeout = 6000
    $request.UserAgent = 'ghost_launcher/2.20 (local favicon cache)'
    $response = $request.GetResponse()
    try {
        $reader = [IO.StreamReader]::new($response.GetResponseStream())
        try { $html = $reader.ReadToEnd() } finally { $reader.Dispose() }
    } finally { $response.Dispose() }
    $title = ''
    if ($html -match '(?is)<title[^>]*>\s*(.*?)\s*</title>') {
        $title = [Net.WebUtility]::HtmlDecode(($Matches[1] -replace '\s+', ' ')).Trim()
    }
    $favicon = $null
    $links = [regex]::Matches($html, '(?is)<link\s+[^>]*>')
    foreach ($match in $links) {
        $tag = $match.Value
        if ($tag -match '(?i)rel\s*=\s*["'']?[^>]*icon' -and $tag -match '(?i)href\s*=\s*["'']([^"'']+)["'']') {
            $favicon = $Matches[1]
            break
        }
    }
    if (-not $favicon) { $favicon = '/favicon.ico' }
    $iconUri = [Uri]::new($uri, [Net.WebUtility]::HtmlDecode($favicon))
    if ($iconUri.Scheme -in @('http','https')) {
        $iconRequest = [System.Net.HttpWebRequest]::Create($iconUri)
        $iconRequest.Timeout = 6000
        $iconRequest.ReadWriteTimeout = 6000
        $iconRequest.UserAgent = 'ghost_launcher/2.20'
        $iconResponse = $iconRequest.GetResponse()
        try {
            $mime = ($iconResponse.ContentType -split ';')[0].Trim().ToLowerInvariant()
            if ($mime -eq 'application/octet-stream' -or $mime -eq 'image/ico') { $mime = 'image/x-icon' }
            $allowed = @('image/png','image/x-icon','image/vnd.microsoft.icon','image/jpeg','image/gif','image/webp','image/svg+xml')
            if ($mime -in $allowed -and ($iconResponse.ContentLength -lt 0 -or $iconResponse.ContentLength -le 524288)) {
                $buffer = New-Object IO.MemoryStream
                try {
                    $inputStream = $iconResponse.GetResponseStream()
                    $chunk = New-Object byte[] 16384
                    while (($count = $inputStream.Read($chunk,0,$chunk.Length)) -gt 0) {
                        $buffer.Write($chunk,0,$count)
                        if ($buffer.Length -gt 524288) { break }
                    }
                    if ($buffer.Length -gt 0 -and $buffer.Length -le 524288) {
                        [IO.File]::WriteAllBytes($env:GHOST_FAVICON_DEST,$buffer.ToArray())
                        [IO.File]::WriteAllText($env:GHOST_FAVICON_MIME,$mime)
                    }
                } finally { $buffer.Dispose() }
            }
        } finally { $iconResponse.Dispose() }
    }
    [Console]::WriteLine($title)
} catch {
    # Offline sites remain addable; the frontend falls back to the host name.
    exit 0
}
