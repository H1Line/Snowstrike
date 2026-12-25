SNOWSTRIKE LINUX VPS SERVER

Target: Linux x86_64, dedicated headless server.
Open inbound UDP 28998 on the VPS firewall, then run:
  chmod +x ./start-vps.sh
  ./start-vps.sh

The first player to connect becomes lobby leader and can start the private match with Esc -> Играть.
Send invited players the VPS public IPv4 address and UDP port. The game has no password yet, so keep the address private.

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
