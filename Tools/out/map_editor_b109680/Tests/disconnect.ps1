param([string]$Client="$PWD\Build\Windows\Snowstrike98.exe",[string]$Server="$PWD\Build\Server\SnowstrikeServer.exe")
$ErrorActionPreference='Stop'
$logs=Join-Path $PWD 'Tools\out'
[void][IO.Directory]::CreateDirectory($logs)
$s=Start-Process $Server -WindowStyle Hidden -ArgumentList "--log-file `"$logs\drop_server.log`" --quit-after 265 -- --port 32787 --bots 3 --map 1" -PassThru
Start-Sleep -Milliseconds 500
$c=Start-Process $Client -WindowStyle Hidden -ArgumentList "--headless --log-file `"$logs\drop_client.log`" --quit-after 630 -- --join 127.0.0.1 --port 32787" -PassThru
$s,$c|Wait-Process -Timeout 21
$log=Get-Content "$logs\drop_client.log" -Raw
$hostLog=Get-Content "$logs\drop_server.log" -Raw
if($hostLog -match 'ERROR|WARNING' -or ($hostLog | Select-String 'STATE play' -AllMatches).Matches.Count -ne 1 -or $hostLog -notmatch 'STATE play #1 peers=4'){throw "Unexpected server start. Check $logs/drop_server.log"}
if($log -notmatch 'STATE play #1 peers=4' -or $log -notmatch 'STATE menu' -or $log -match 'ERROR'){throw $log}
Write-Output 'PASS disconnected client returned to menu'