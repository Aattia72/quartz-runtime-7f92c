# Tạo lối tắt có biểu tượng HPFN cho run.bat, stop.bat và public.bat.
# File .bat không gắn được biểu tượng riêng, nên script này tạo file .lnk trỏ vào chúng.
# Lối tắt chứa đường dẫn tuyệt đối của máy này, nên *.lnk nằm trong .gitignore.
# Cách dùng: powershell -NoProfile -ExecutionPolicy Bypass -File tools\make-shortcuts.ps1 [-Desktop]
param([switch]$Desktop)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$icon = Join-Path $root 'dashboard\public\favicon.ico'
if (-not (Test-Path $icon)) { throw "Không thấy biểu tượng: $icon" }
$items = @(
    @{ Name = 'HPFN - Bật';       Bat = 'run.bat';    Note = 'Bật máy chủ HPFN và mở trang web' },
    @{ Name = 'HPFN - Tắt';       Bat = 'stop.bat';   Note = 'Tắt máy chủ HPFN và đường dẫn công khai' },
    @{ Name = 'HPFN - Công khai'; Bat = 'public.bat'; Note = 'Bật máy chủ và mở đường dẫn công khai cho giám khảo' }
)
$targets = @($root)
if ($Desktop) { $targets += [Environment]::GetFolderPath('Desktop') }
$shell = New-Object -ComObject WScript.Shell
foreach ($dir in $targets) {
    foreach ($item in $items) {
        $bat = Join-Path $root $item.Bat
        if (-not (Test-Path $bat)) { throw "Không thấy $bat" }
        $path = Join-Path $dir ($item.Name + '.lnk')
        # WScript.Shell không lưu được tên có dấu: lưu tên tạm ASCII rồi đổi tên.
        $temp = Join-Path $dir ('hpfn-shortcut-' + [guid]::NewGuid().ToString('N') + '.lnk')
        $link = $shell.CreateShortcut($temp)
        $link.TargetPath = $bat
        $link.WorkingDirectory = $root
        $link.IconLocation = "$icon,0"
        $link.Description = $item.Note
        $link.Save()
        Move-Item -LiteralPath $temp -Destination $path -Force
        Write-Host "Đã tạo: $path"
    }
}
