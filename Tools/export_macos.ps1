param([string]$Godot='D:\steam2\steamapps\common\Godot Engine\godot.windows.opt.tools.64.exe')
$ErrorActionPreference='Stop'
Push-Location (Split-Path $PSScriptRoot)
try {
    & $Godot --headless --path . --export-release macOS Build/Snowstrike-macOS.zip 2>&1 | Out-File Tools/out/exportMacOS.log
    if($LASTEXITCODE -ne 0){
        Get-Content Tools/out/exportMacOS.log -Tail 30
        throw 'Godot macOS export failed'
    }
    $distribution=Split-Path $Godot
    $license=Join-Path $distribution 'LICENSE.txt'
    $notices=Join-Path $distribution 'COPYRIGHT.txt'
    if(!(Test-Path $license) -or !(Test-Path $notices)){throw 'Godot legal notices not found next to the executable'}
    python Tools/verify_macos.py Build/Snowstrike-macOS.zip $license $notices
    if($LASTEXITCODE -ne 0){throw 'macOS ZIP verification failed'}
} finally {
    Pop-Location
}
