param([string]$Client="$PWD\Build\Windows\Snowstrike98.exe",[switch]$Radmin)
$ErrorActionPreference='Stop'
$logs=Join-Path $PWD 'Tools\out'
[void][IO.Directory]::CreateDirectory($logs)
$ip='127.0.0.1'
$network=''
if($Radmin){
    $ip=(Get-NetIPAddress -AddressFamily IPv4 -InterfaceAlias 'Radmin VPN' -AddressState Preferred | Select-Object -First 1).IPAddress
    if(!$ip -or !$ip.StartsWith('26.')){throw 'No local Radmin address'}
    $network='--radmin'
}
function Start-GamePeer([string]$Name,[int]$Frames,[string]$Options){
    Start-Process -FilePath $Client -WindowStyle Hidden -PassThru -ArgumentList "--headless --max-fps 60 --quit-after $Frames --log-file `"$logs\$Name.log`" -- --volatile $Options"
}
$mock=[Net.Sockets.UdpClient]::new([Net.IPEndPoint]::new([Net.IPAddress]::Loopback,0))
try {
    $quiet=Start-GamePeer 'join_silent' 753 "--join 127.0.0.1 --port $($mock.Client.LocalEndPoint.Port)"
    $s=Start-GamePeer 'join_host' 412 "--host --port 28998 $network"
    Start-Sleep -Milliseconds 700
    $c=Start-GamePeer 'join_guest' 215 "--join ${ip}:28998"
    $s,$c,$quiet | Wait-Process -Timeout 28
} finally {
    $mock.Dispose()
}
$hostLog=Get-Content "$logs\join_host.log" -Raw
$guestLog=Get-Content "$logs\join_guest.log" -Raw
$quietLog=Get-Content "$logs\join_silent.log" -Raw
if(($hostLog+$guestLog+$quietLog) -match 'ERROR|WARNING'){throw "Check join_*.log"}
if($hostLog -notmatch 'NET listening UDP 28998' -or $guestLog -notmatch 'STATE lobby #0 peers=2'){throw 'Lobby failed'}
if($Radmin -and ($hostLog -notmatch 'Radmin only=true' -or $guestLog -notmatch 'Radmin bind=true')){throw 'Radmin bind failed'}
if($quietLog -notmatch 'STATE joining' -or $quietLog -notmatch 'STATE menu'){throw 'No return from unreachable host'}
Write-Output 'PASS manual lobby, IP:port, silent UDP timeout'
