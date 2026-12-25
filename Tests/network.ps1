param([string]$Godot='D:\steam2\steamapps\common\Godot Engine\godot.windows.opt.tools.64.exe',[int]$Clients=2,[string]$Server=$Godot,[switch]$Listen,[switch]$Graphics,
    [ipaddress]$Address='127.0.0.1',[ValidateRange(1,65535)][int]$Port=32781)
$ErrorActionPreference='Stop'
$logs=Join-Path $PWD 'Tools\out'
[void][IO.Directory]::CreateDirectory($logs)
$jobs=@()
foreach($i in 0..$Clients){
    $role=if($i -eq 0){if($Listen){'--host'}else{'--server'}}else{"--join $Address"}
    $file=if($i -eq 0){$Server}else{$Godot}
    $display=if($Graphics -and ($i -gt 0 -or $Listen)){"--resolution 800x450"}else{"--headless"}
    $jobs+=Start-Process -FilePath $file -WindowStyle Hidden -ArgumentList "$display --script res://Tests/network.gd --log-file `"$logs\peer$i.log`" -- --volatile --probe --mode 3 $role --port $Port" -PassThru
    Start-Sleep -Milliseconds 200
}
$jobs | Wait-Process -Timeout 44
foreach($i in 0..$Clients){
    $log=Get-Content "$logs\peer$i.log" -Raw
    if($log -match 'ERROR|TIMEOUT|WARNING' -or $log -notmatch 'PROBE DONE' -or $log -notmatch 'STATE end' -or $log -notmatch 'STATE play #2' -or $log -notmatch 'shots=[1-9]' -or $log -notmatch 'wind=[1-9]' -or $log -notmatch 'ROUND 1 attack=0' -or $log -match 'ROUND 2|attack=1' -or $log -notmatch 'owned=\[7\]' -or $log -notmatch 'kind=0'){throw "See Tools/out/peer$i.log"}
    if($i -eq 0 -and $log -notmatch ("STATE end #1 peers="+($Clients+[int]$Listen.IsPresent)+" ")){throw "Incorrect peer count"}

    Write-Output "PASS $i"
}
