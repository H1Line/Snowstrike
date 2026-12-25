param([string]$Godot='D:\steam2\steamapps\common\Godot Engine\godot.windows.opt.tools.64.exe',[switch]$District)
$level=if($District){'res://Maps/Neighbourhood.tscn'}else{'res://Level/TechnicalTest.tscn'}
$ErrorActionPreference='Stop'
$logs=Join-Path $PWD 'Tools\out'
[void][IO.Directory]::CreateDirectory($logs)
$jobs=@()
foreach($i in 0..2){
    $role=@('--host','--join 127.0.0.1','--join 127.0.0.1 --late')[$i]
    $jobs+=Start-Process -FilePath $Godot -WindowStyle Hidden -PassThru -ArgumentList "--headless --log-file `"$logs\sync$i.log`" --script res://Tests/replication.gd -- --volatile --level $level --mode 3 $role --port 32796"
    if($i -eq 0){Start-Sleep -Milliseconds 500}
    if($i -eq 1){Start-Sleep -Milliseconds 4400}
}
$jobs|Wait-Process -Timeout 26
foreach($i in 0..2){
    $log=Get-Content "$logs\sync$i.log" -Raw
    if($log -match 'ERROR|WARNING|FAIL' -or $log -notmatch 'PASS'){throw "Check sync$i.log"}
    Write-Output "PASS ENet $i"
}
