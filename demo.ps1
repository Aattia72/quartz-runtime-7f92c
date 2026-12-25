param(
    [int]$Port = 8080,
    [switch]$NoBrowser,
    [switch]$Smoke,
    [switch]$Start,
    [switch]$Stop,
    [switch]$Rebuild,
    [switch]$Plain,
    [switch]$Public,
    [ValidateSet('auto','cloudflare','tailscale')][string]$Tunnel = 'auto'
)

$ErrorActionPreference = 'Stop'
$server = $null
$keepRunning = $false
$mutex = $null
$locked = $false
$stateFile = Join-Path $PSScriptRoot 'target/hpfn-server.pid'
$tunnelFile = Join-Path $PSScriptRoot 'target/hpfn-tunnel.state'
$publicFile = Join-Path $PSScriptRoot 'target/hpfn-public-url.txt'
$cloudflareLog = Join-Path $PSScriptRoot 'target/cloudflared.log'
$simdBinary = 'target-simd/release/hpfn-server.exe'
$plainBinary = 'target/release/hpfn-server.exe'
$url = "http://127.0.0.1:$Port"

function Get-HpfnServer {
    if (!(Test-Path -LiteralPath $stateFile -PathType Leaf)) { return }
    $state = Get-Content -LiteralPath $stateFile -Raw
    if ($state -match '^([1-9][0-9]{0,9}) ([1-9][0-9]{0,4})\r?\n?\z' -and
        [long]$Matches[1] -le [int]::MaxValue -and [int]$Matches[2] -le 65535) {
        $running = Get-Process -Id ([int]$Matches[1]) -ErrorAction SilentlyContinue
        $paths = @((Join-Path $PSScriptRoot $simdBinary), (Join-Path $PSScriptRoot $plainBinary))
        if ($running -and $paths -contains $running.Path -and !$running.HasExited) {
            return [pscustomobject]@{ Process = $running; Port = [int]$Matches[2] }
        }
    }
    Remove-Item -LiteralPath $stateFile
}

function Get-CloudflaredPath {
    $local = Join-Path $PSScriptRoot 'target/tools/cloudflared.exe'
    if (Test-Path -LiteralPath $local -PathType Leaf) { return (Resolve-Path -LiteralPath $local).Path }
    return (Get-Command cloudflared.exe -CommandType Application -ErrorAction SilentlyContinue).Path
}

function Get-TailscalePath {
    $path = (Get-Command tailscale.exe -CommandType Application -ErrorAction SilentlyContinue).Path
    if ($path) { return $path }
    $path = 'C:\Program Files\Tailscale\tailscale.exe'
    if (Test-Path -LiteralPath $path -PathType Leaf) { return $path }
}

function Invoke-Tailscale($Exe, [string[]]$Arguments) {
    # Windows PowerShell 5.1 can throw on stderr even when the CLI exits 0.
    $ErrorActionPreference = 'Continue'
    $output = & $Exe @Arguments 2>$null
    if ($LASTEXITCODE -ne 0) { throw 'Tailscale' }
    if ($Arguments[0] -eq 'status') {
        return ($output | ConvertFrom-Json -ErrorAction Stop).Self.DNSName.TrimEnd('.')
    }
}

function Get-HpfnTunnel {
    $state = Get-Content -LiteralPath $tunnelFile -Raw
    if ($state -cmatch '^cloudflare ([1-9][0-9]{0,9}) (https://[a-z0-9-]+\.trycloudflare\.com)\r?\n?\z' -and
        [long]$Matches[1] -le [int]::MaxValue) {
        $running = Get-Process -Id ([int]$Matches[1]) -ErrorAction SilentlyContinue
        if ($running -and $running.Path -and $running.Path -eq (Get-CloudflaredPath) -and !$running.HasExited) {
            return [pscustomobject]@{ Provider = 'Cloudflare'; Process = $running; Url = $Matches[2] }
        }
    } elseif ($state -cmatch '^tailscale 0 (https://(?:[a-z0-9-]+\.)+ts\.net)\r?\n?\z') {
        return [pscustomobject]@{ Provider = 'Tailscale'; Url = $Matches[1] }
    }
}

function Stop-CloudflareTunnel($Process) {
    if (!$Process.HasExited) {
        Stop-Process -Id $Process.Id
        if (!$Process.WaitForExit(10000)) { throw 'Cloudflare' }
    }
    Remove-Item -LiteralPath $cloudflareLog -ErrorAction SilentlyContinue
}

function Stop-HpfnTunnel($Active) {
    if ($Active.Provider -eq 'Cloudflare') {
        Stop-CloudflareTunnel $Active.Process
    } elseif ($Active.Provider -eq 'Tailscale') {
        $exe = Get-TailscalePath
        if ($exe) { Invoke-Tailscale $exe @('funnel', 'reset') }
    }
    Remove-Item -LiteralPath $tunnelFile
    Remove-Item -LiteralPath $publicFile -ErrorAction SilentlyContinue
}

function Test-PublicUrl($Provider, $PublicUrl, $Process) {
    $timer = [Diagnostics.Stopwatch]::StartNew()
    $name = ([uri]$PublicUrl).Host
    while ($timer.Elapsed.TotalSeconds -lt 60) {
        if ($Process -and $Process.HasExited) { return $false }
        try {
            if ($Provider -eq 'Cloudflare') {
                # Avoid caching NXDOMAIN locally while the quick tunnel propagates.
                $ip = Resolve-DnsName $name -Server 1.1.1.1 -Type A -DnsOnly -QuickTimeout -WarningAction SilentlyContinue |
                    Where-Object IPAddress | Select-Object -First 1 -ExpandProperty IPAddress
                $remaining = [int][Math]::Floor(60 - $timer.Elapsed.TotalSeconds)
                if ($ip -and $remaining -gt 0) {
                    $seconds = [Math]::Min(15, $remaining)
                    $body = & curl.exe -fs --max-time $seconds --resolve "$($name):443:$ip" "$PublicUrl/healthz" 2>$null
                    if ($LASTEXITCODE -eq 0 -and "$body".Trim() -ceq 'ok' -and !$Process.HasExited) { return $true }
                }
            } else {
                $seconds = [Math]::Min(15, [int][Math]::Ceiling(60 - $timer.Elapsed.TotalSeconds))
                $health = Invoke-WebRequest -UseBasicParsing -Uri "$PublicUrl/healthz" -TimeoutSec $seconds
                if ($health.StatusCode -eq 200 -and $health.Content.Trim() -ceq 'ok') { return $true }
            }
        } catch {
            # DNS and HTTPS may become ready at different times.
        }
        Start-Sleep -Seconds 1
    }
    return $false
}

function Wait-CloudflareUrl($Process) {
    $timer = [Diagnostics.Stopwatch]::StartNew()
    while (!$Process.HasExited -and $timer.Elapsed.TotalSeconds -lt 30) {
        $log = Get-Content -LiteralPath $cloudflareLog -Raw -ErrorAction SilentlyContinue
        if ($log -cmatch 'https://[a-z0-9-]+\.trycloudflare\.com') { return $Matches[0] }
        Start-Sleep -Milliseconds 250
    }
}

function Start-CloudflareTunnel($LocalPort) {
    $exe = Get-CloudflaredPath
    if (!$exe) {
        Write-Host 'Chưa có cloudflared. Cài bằng: winget install --id Cloudflare.cloudflared'
        return
    }
    $child = $null
    $savedTunnel = $false
    try {
        if (Test-Path -LiteralPath $cloudflareLog) { Remove-Item -LiteralPath $cloudflareLog }
        $child = Start-Process -FilePath $exe -WindowStyle Hidden -WorkingDirectory $PSScriptRoot -PassThru `
            -ArgumentList 'tunnel', '--no-autoupdate', '--url', "http://127.0.0.1:$LocalPort", '--logfile', 'target/cloudflared.log'
        $link = Wait-CloudflareUrl $child
        # The provider's startup log is temporary input. Retry cleanup at stop if locked.
        Remove-Item -LiteralPath $cloudflareLog -ErrorAction SilentlyContinue
        if ($link -and (Test-PublicUrl 'Cloudflare' $link $child)) {
            Set-Content -LiteralPath $tunnelFile -Encoding Ascii -Value "cloudflare $($child.Id) $link"
            $savedTunnel = $true
            return $link
        }
    } catch {
        # Only expose the public URL or the localized failure message.
    } finally {
        if ($child -and !$savedTunnel) { Stop-CloudflareTunnel $child }
    }
    Write-Host 'Cloudflare không mở được đường dẫn công khai.'
}

function Start-TailscaleFunnel($LocalPort) {
    $exe = Get-TailscalePath
    if (!$exe) {
        Write-Host 'Chưa có Tailscale. Xem hướng dẫn trong README, mục Đường dẫn công khai.'
        return
    }
    try {
        Invoke-Tailscale $exe @('funnel', '--bg', '--yes', $LocalPort)
        $name = Invoke-Tailscale $exe @('status', '--json')
        if ($name -cmatch '^(?:[a-z0-9-]+\.)+ts\.net\z' -and (Test-PublicUrl 'Tailscale' "https://$name")) {
            $link = "https://$name"
            Set-Content -LiteralPath $tunnelFile -Encoding Ascii -Value "tailscale 0 $link"
            return $link
        }
    } catch {
        # Discard private device details and reset any partial configuration.
    }
    try { Invoke-Tailscale $exe @('funnel', 'reset') } catch { }
    Write-Host 'Tailscale không mở được đường dẫn công khai.'
}

function Open-HpfnTunnel($LocalPort) {
    $link = $null
    if (Test-Path -LiteralPath $tunnelFile -PathType Leaf) {
        $active = Get-HpfnTunnel
        if ($active -and (Test-PublicUrl $active.Provider $active.Url $active.Process)) {
            $provider = $active.Provider
            $link = $active.Url
        } else {
            Stop-HpfnTunnel $active
        }
    }
    if (!$link -and $Tunnel -ne 'tailscale') {
        $provider = 'Cloudflare'
        $link = Start-CloudflareTunnel $LocalPort
    }
    if (!$link -and $Tunnel -ne 'cloudflare') {
        $provider = 'Tailscale'
        $link = Start-TailscaleFunnel $LocalPort
    }
    if (!$link) {
        $script:failure = "Máy chủ vẫn chạy trên máy này tại http://127.0.0.1:$LocalPort, nhưng chưa có đường dẫn công khai."
        throw $script:failure
    }
    $script:failure = 'Không lưu được đường dẫn công khai.'
    Set-Content -LiteralPath $publicFile -Encoding Ascii -Value $link
    Write-Host ''
    Write-Host "ĐƯỜNG DẪN CÔNG KHAI ($provider):"
    Write-Host $link
    $script:failure = 'Không chép được đường dẫn vào clipboard.'
    Set-Clipboard -Value $link
    Write-Host 'Đã chép vào clipboard. Gửi đường dẫn này cho giám khảo.'
    Write-Host 'Bấm đúp stop.bat để tắt cả máy chủ và đường dẫn công khai.'
    if (!$NoBrowser) {
        $script:failure = "Không mở được trình duyệt tại $link."
        Start-Process -FilePath $link
    }
}

Push-Location -LiteralPath $PSScriptRoot
try {
    if ($Public -and !$Start) {
        $failure = '-Public chỉ dùng cùng -Start.'
        throw $failure
    }
    if (($Start -and $Stop) -or ($Smoke -and ($Start -or $Stop))) {
        $failure = 'Chỉ chọn một trong -Start, -Stop, -Smoke.'
        throw $failure
    }
    if ($Start -or $Stop) {
        # Serialize double-clicks until the PID file and the server agree.
        $failure = 'Không kiểm tra được trạng thái máy chủ.'
        $mutex = [Threading.Mutex]::new($false, 'Local\HPFN-' + $PSScriptRoot.ToUpperInvariant().Replace('\', '/'))
        try { $locked = $mutex.WaitOne() }
        catch [Threading.AbandonedMutexException] { $locked = $true }
        if ($Stop -and (Test-Path -LiteralPath $tunnelFile -PathType Leaf)) {
            $failure = 'Không tắt được đường dẫn công khai.'
            Stop-HpfnTunnel (Get-HpfnTunnel)
            Write-Host 'Đã tắt đường dẫn công khai.'
            $failure = 'Không kiểm tra được trạng thái máy chủ.'
        }
        $saved = Get-HpfnServer
        if ($Stop) {
            if (!$saved) {
                Write-Host 'HPFN chưa chạy.'
                exit 0
            }
            $failure = 'Không tắt được máy chủ.'
            Stop-Process -Id $saved.Process.Id
            if (!$saved.Process.WaitForExit(10000)) { throw $failure }
            Remove-Item -LiteralPath $stateFile
            Write-Host 'Đã tắt HPFN.'
            exit 0
        }
        if ($saved) {
            $url = "http://127.0.0.1:$($saved.Port)"
            $failure = "Máy chủ chưa sẵn sàng tại $url."
            $health = Invoke-WebRequest -UseBasicParsing -Uri "$url/healthz" -TimeoutSec 1
            if ($health.Content.Trim() -ne 'ok' -or $saved.Process.HasExited) { throw $failure }
            Write-Host "HPFN đang chạy tại $url"
            if ($Public) {
                $failure = 'Không mở được đường dẫn công khai.'
                Open-HpfnTunnel $saved.Port
            } elseif (!$NoBrowser) {
                $failure = "Không mở được trình duyệt tại $url."
                Start-Process -FilePath $url
            }
            exit 0
        }
    }

    $failure = 'Không dựng được máy chủ bằng Cargo.'
    $binary = $simdBinary
    if ($Plain -or $Rebuild -or !(Test-Path -LiteralPath $binary -PathType Leaf)) {
        $binary = $plainBinary
    }
    if ($Rebuild -or !(Test-Path -LiteralPath $binary -PathType Leaf)) {
        cargo build --release --offline --bin hpfn-server
        if ($LASTEXITCODE -ne 0) { throw $failure }
    }

    if ($Rebuild -or !(Test-Path -LiteralPath 'web/index.html' -PathType Leaf)) {
        if (!(Test-Path -LiteralPath 'dashboard/node_modules' -PathType Container)) {
            $failure = 'Không cài được các gói cho website.'
            npm.cmd --prefix dashboard ci
            if ($LASTEXITCODE -ne 0) { throw $failure }
        }
        $failure = 'Không dựng được website.'
        npm.cmd --prefix dashboard run build
        if ($LASTEXITCODE -ne 0) { throw $failure }
    }

    $failure = 'Thiếu tệp dữ liệu data/train/set_000700.json.'
    if (!(Test-Path -LiteralPath 'data/train/set_000700.json' -PathType Leaf)) { throw $failure }

    $failure = 'Hãy chọn -Port từ 1 đến 65535.'
    if ($Port -lt 1 -or $Port -gt 65535) { throw $failure }
    $failure = "Không kiểm tra được cổng $Port."
    $listeners = [Net.NetworkInformation.IPGlobalProperties]::GetIPGlobalProperties().GetActiveTcpListeners()
    if ($listeners.Port -contains $Port) {
        $failure = "Cổng $Port đang được sử dụng. Hãy chọn cổng khác bằng -Port."
        throw $failure
    }

    $failure = "Không khởi động được máy chủ trên cổng $Port."
    $window = if ($Start) { @{ WindowStyle = 'Hidden' } } else { @{ NoNewWindow = $true } }
    $server = Start-Process -FilePath (Join-Path $PSScriptRoot $binary) @window -PassThru `
        -ArgumentList '--bind', "127.0.0.1:$Port", '--data', 'data/train' -WorkingDirectory $PSScriptRoot
    $timer = [Diagnostics.Stopwatch]::StartNew()
    while ($true) {
        if ($server.HasExited) {
            $failure = "Máy chủ đã dừng khi khởi động (mã $($server.ExitCode))."
            throw $failure
        }
        if ($timer.Elapsed.TotalSeconds -ge 30) {
            $failure = 'Máy chủ chưa sẵn sàng sau 30 giây.'
            throw $failure
        }
        try {
            $health = Invoke-WebRequest -UseBasicParsing -Uri "$url/healthz" -TimeoutSec 1
            if ($health.Content.Trim() -eq 'ok' -and !$server.HasExited) { break }
        } catch [System.Net.WebException] {
            # The listener may still be starting.
        }
        Start-Sleep -Milliseconds 150
    }

    if ($Smoke) {
        $failure = 'Không chạy được bài kiểm tra. Hãy kiểm tra Node.js.'
        node dashboard/scripts/smoke.mjs --base $url
        $code = $LASTEXITCODE
        if ($code -ne 0) { Write-Host 'Kiểm tra demo thất bại.' }
        exit $code
    }

    if ($Start) {
        $failure = 'Không lưu được trạng thái máy chủ.'
        [IO.Directory]::CreateDirectory((Split-Path -Parent $stateFile)) | Out-Null
        Set-Content -LiteralPath $stateFile -Encoding Ascii -Value "$($server.Id) $Port"
        if ($Public) {
            # The local server must survive a failed public connection.
            $keepRunning = $true
            Write-Host "Đã bật HPFN tại $url"
            $failure = 'Không mở được đường dẫn công khai.'
            Open-HpfnTunnel $Port
            exit 0
        }
    } else {
        Write-Host $url
        Write-Host 'Nhấn Ctrl+C để dừng'
    }
    if (!$NoBrowser) {
        $failure = "Không mở được trình duyệt tại $url."
        Start-Process -FilePath $url
    }
    if ($Start) {
        Write-Host "Đã bật HPFN tại $url"
        Write-Host 'Bấm đúp stop.bat để tắt máy chủ.'
        $keepRunning = $true
        exit 0
    }
    $failure = 'Máy chủ đã dừng do lỗi.'
    while (!$server.WaitForExit(250)) { }
    if ($server.ExitCode -ne 0) { throw $failure }
} catch {
    Write-Host $failure
    exit 1
} finally {
    if ($server -and !$keepRunning) {
        if (!$server.HasExited) {
            Stop-Process -Id $server.Id -Force -ErrorAction SilentlyContinue
            $server.WaitForExit()
        }
        if ($Start) { Remove-Item -LiteralPath $stateFile -ErrorAction SilentlyContinue }
    }
    if ($locked) { $mutex.ReleaseMutex() }
    if ($mutex) { $mutex.Dispose() }
    Pop-Location
}
