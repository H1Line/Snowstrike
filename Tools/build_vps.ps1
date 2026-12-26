param([string]$Godot='D:\steam2\steamapps\common\Godot Engine\godot.windows.opt.tools.64.exe')
$ErrorActionPreference='Stop'
Push-Location (Split-Path $PSScriptRoot)
try {
    [void](New-Item 'Build/LinuxServer' -ItemType Directory -Force)
    [void](New-Item 'Tools/out' -ItemType Directory -Force)
    $log='Tools/out/exportLinuxServer.log'
    & $Godot --headless --path . --export-release LinuxServer Build/LinuxServer/SnowstrikeServer.x86_64 2>&1 | Out-File $log
    if($LASTEXITCODE -ne 0 -or (Select-String -Path $log -Pattern '^ERROR:|^SCRIPT ERROR:')){
        Get-Content $log -Tail 30
        throw 'Linux VPS server export failed. Check that the Linux export template is installed.'
    }
    Copy-Item (Join-Path (Split-Path $Godot) 'LICENSE.txt') 'Build/LinuxServer/Godot-License.txt'
    Copy-Item (Join-Path (Split-Path $Godot) 'COPYRIGHT.txt') 'Build/LinuxServer/Godot-Notices.txt'
    Set-Content 'Build/LinuxServer/README.txt' @'
SNOWSTRIKE LINUX VPS SERVER

Target: Linux x86_64, dedicated headless server.
Open inbound UDP 28998 on the VPS firewall, then run:
  chmod +x ./start-vps.sh
  ./start-vps.sh

The first player to connect becomes lobby leader and can start the private match with Esc -> Играть.
Send invited players the VPS public IPv4 address and UDP port. The game has no password yet, so keep the address private.

For automatic 5v5 matchmaking, run MATCHMAKING=1 ./start-vps.sh or set
MATCHMAKING=1 in the Compose .env file. This replaces private hosting on
this port. Queues are separate for each mode and share one active match.
Clients automatically check the playtest VPS in Play. For another server,
launch the client with -- --match-host HOST:PORT.

Optional environment settings:
  PORT=28998  MODE=3  MAP=0  BOTS=0
Example:
  PORT=30000 MODE=3 BOTS=4 ./start-vps.sh

The shell script sets the executable bit and starts the server. Stop it with Ctrl+C.

For automatic restart, use the included systemd unit:
  sudo useradd --system --home /opt/snowstrike --shell /usr/sbin/nologin snowstrike
  sudo chown -R snowstrike:snowstrike /opt/snowstrike
  sudo cp /opt/snowstrike/snowstrike.service /etc/systemd/system/
  sudo systemctl daemon-reload
  sudo systemctl enable --now snowstrike
  sudo journalctl -u snowstrike -f
'@ -Encoding UTF8
    $archive='Build/Snowstrike-VPS-Linux.zip'
    Copy-Item 'Tools/docker/compose.yaml','Tools/docker/Dockerfile' -Destination 'Build/LinuxServer'
    Compress-Archive -LiteralPath 'Build/LinuxServer/SnowstrikeServer.x86_64','Build/LinuxServer/start-vps.sh','Build/LinuxServer/snowstrike.service','Build/LinuxServer/README.txt','Build/LinuxServer/Godot-License.txt','Build/LinuxServer/Godot-Notices.txt','Build/LinuxServer/compose.yaml','Build/LinuxServer/Dockerfile' -DestinationPath $archive -Force
    Get-Item $archive | Select-Object Name,Length,LastWriteTime
} finally {
    Pop-Location
}
