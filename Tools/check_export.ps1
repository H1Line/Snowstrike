param([Parameter(Mandatory)][ValidateSet('Windows','Server')][string]$Target)
$ErrorActionPreference='Stop'
$dir=Join-Path (Split-Path $PSScriptRoot) "Build/$Target"
$binary=if($Target -eq 'Windows'){'Snowstrike.exe'}else{'SnowstrikeServer.exe'}
$log=Join-Path $PSScriptRoot "out/launch$Target.log"
# Validate resources after the release template has decoded the exported scenes.
$port=Get-Random -Minimum 49152 -Maximum 65535
$process=Start-Process -FilePath (Join-Path $dir $binary) -WorkingDirectory $dir -WindowStyle Hidden -PassThru -ArgumentList "--headless --quit-after 18 --log-file `"$log`" -- --volatile --host --mode 3 --port $port"
if(!$process.WaitForExit(30000)){throw "Timeout launching $binary"}
$result=Get-Content -LiteralPath $log -Raw
if($process.ExitCode -ne 0 -or $result -notmatch 'STATE lobby' -or $result -match 'ERROR:|MAP \['){
    throw "Failed to load the assault map in $binary. See $log"
}
Write-Output "PASS release map $Target"
