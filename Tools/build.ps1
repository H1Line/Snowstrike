param(
 [string]$Godot='D:\steam2\steamapps\common\Godot Engine\godot.windows.opt.tools.64.exe',
 [string]$Blender='D:\steam2\steamapps\common\Blender\blender.exe',
 [switch]$RebuildArt
)
$ErrorActionPreference='Stop'
Push-Location (Split-Path $PSScriptRoot)
try {
    foreach ($dir in 'Build/Windows','Build/Server','Tools/out'){
        [void](New-Item $dir -ItemType Directory -Force)
    }
    function Invoke-WinterStep([string]$Name,[string]$File,[string[]]$Arguments){
        $log="Tools/out/$Name.log"
        & $File @Arguments 2>&1 | Out-File $log
        if($LASTEXITCODE -ne 0 -or (Select-String -Path $log -Pattern 'SCRIPT ERROR:|^ERROR:|^FAIL ')){
            Get-Content $log -Tail 22
            throw "Check $log"
        }
        Write-Output "PASS $Name"
    }
    if($RebuildArt){
        Invoke-WinterStep 'blender' $Blender @('-b','--factory-startup','--python-exit-code','1','-P','Tools/front_art.py')
        Invoke-WinterStep 'gadgets' $Blender @('-b','--factory-startup','--python-exit-code','1','-P','Tools/gadgets.py')
        Invoke-WinterStep 'studies' $Blender @('-b','Tools/source/Front.blend','--python-exit-code','1','-P','Tools/export_front.py')
        $oldPath=$env:PYTHONPATH
        try {
            if(Test-Path 'Build/paintdeps'){$env:PYTHONPATH="$(Resolve-Path 'Build/paintdeps');$oldPath"}
            Invoke-WinterStep 'surfaces_source' 'python' @('Tools/surface_library.py')
        } finally { $env:PYTHONPATH=$oldPath }
        Invoke-WinterStep 'courtyard' $Blender @('-b','--factory-startup','--python-exit-code','1','-P','Tools/models.py','--','--environment')
        foreach($item in Get-ChildItem 'Assets/models' -Filter '*.glb' -File){
            if($item.Name -in 'skater.glb','winter.glb'){continue}
            Copy-Item -LiteralPath (Join-Path 'Tools/out/models' $item.Name) -Destination $item.FullName
        }
        Invoke-WinterStep 'district_art' $Blender @('-b','--factory-startup','--python-exit-code','1','-P','Tools/district_art.py')
        Invoke-WinterStep 'district_mesh' $Godot @('--headless','--script','res://Tools/district_mesh.gd')
        Invoke-WinterStep 'audio' 'python' @('Tools/sounds.py')
    }
    Invoke-WinterStep 'import' $Godot @('--headless','--editor','--import','--','--check-map-tools')
    if(!(Select-String -Path 'Tools/out/import.log' -Pattern 'PASS editor map validation')){throw 'Map Tools editor validation did not run'}
    foreach($name in 'surfaces','hold','matchmaking','check','grip','climb','ledge','physics','throws','ttk','snow','routes','match','assault','sides','front','transit','inventory','map_tools','district','district_bots','dev_panel','bot_aim','bot_routes'){
        Invoke-WinterStep $name $Godot @('--headless','--fixed-fps','60','--script',"res://Tests/$name.gd",'--','--volatile')
    }
    Invoke-WinterStep 'connection' $Godot @('--headless','--script','res://Tests/connection.gd','--','--volatile')
    Invoke-WinterStep 'expressions' $Godot @('--headless','--fixed-fps','60','--script','res://Tests/expressions.gd','--','--volatile')
    Invoke-WinterStep 'winter' $Godot @('--headless','--fixed-fps','60','--script','res://Tests/winter.gd','--','--volatile')
    Invoke-WinterStep 'cases' $Godot @('--fixed-fps','60','--script','res://Tests/cases.gd','--','--volatile')
    Invoke-WinterStep 'medicine' $Godot @('--script','res://Tests/medicine.gd','--','--volatile')
    Invoke-WinterStep 'ui' $Godot @('--script','res://Tests/ui.gd','--','--volatile')
    Invoke-WinterStep 'admin' $Godot @('--script','res://Tests/admin.gd','--','--volatile')
    Invoke-WinterStep 'wheel' $Godot @('--script','res://Tests/wheel.gd','--','--volatile')
    Invoke-WinterStep 'spectator' $Godot @('--script','res://Tests/spectator.gd','--','--volatile')
    Invoke-WinterStep 'sights' $Godot @('--script','res://Tests/sights.gd','--','--volatile')
    foreach($target in 'Windows','Server'){
        Invoke-WinterStep "export$target" $Godot @('--headless','--export-release',$target)
        & "$PSScriptRoot/check_export.ps1" -Target $target
        Copy-Item (Join-Path (Split-Path $Godot) 'LICENSE.txt') "Build/$target/Godot-License.txt"
        Copy-Item (Join-Path (Split-Path $Godot) 'COPYRIGHT.txt') "Build/$target/Godot-Notices.txt"
    }
} finally {
    Pop-Location
}
