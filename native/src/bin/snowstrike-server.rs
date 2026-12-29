//! Dedicated private matches without a window, audio device or engine.
use anyhow::{Context, Result, bail, ensure};
use snowstrike::{
    arena::Map,
    bots::Difficulty,
    net::{DEFAULT_PORT, Leadership, Server},
    training::{Mode, Practice},
};
use std::{
    io::{self, Write},
    net::{IpAddr, Ipv4Addr, SocketAddr},
    sync::mpsc,
    time::{SystemTime, UNIX_EPOCH},
};

const HELP: &str = "Snowstrike — выделенный сервер
  --bind IP             Адрес привязки, по умолчанию 0.0.0.0
  --port N              UDP-порт, по умолчанию 28998. Ноль выбирает свободный порт
  --mode N              Режим 0–5, по умолчанию наступление и оборона
  --map N               Карта 0–5. Карты 4 и 5 имеют свой режим
  --bots N              Количество ботов, по умолчанию 0
  --difficulty N        Уровень ботов, 0–2
  --host-ip IP          Ведущий с указанного адреса
  --host-first-client   Ведущим становится первый подключившийся игрок
Без этих двух параметров ведущий подключается с этого ПК по петлевому адресу.";

#[derive(Default)]
struct Options {
    bind: Option<IpAddr>,
    port: Option<u16>,
    setup: Practice,
    leader: Leadership,
}

impl Options {
    fn parse(mut args: impl Iterator<Item = String>) -> Result<Self> {
        let mut options = Self::default();
        options.setup.bots = 0;
        let mut mode = None;
        let mut map = None;
        while let Some(key) = args.next() {
            let mut value = || {
                args.next()
                    .with_context(|| format!("Для {key} нужно значение"))
            };
            match key.as_str() {
                "--server" => {}
                "--bind" => options.bind = Some(value()?.parse().context("Адрес привязки")?),
                "--port" => options.port = Some(value()?.parse().context("UDP-порт")?),
                "--bots" => options.setup.bots = value()?.parse().context("Число ботов")?,
                "--mode" => {
                    mode = Some(
                        *Mode::ALL
                            .get(value()?.parse::<usize>()?)
                            .context("Режим от 0 до 5")?,
                    )
                }
                "--map" => {
                    map = Some(
                        *Map::ALL
                            .get(value()?.parse::<usize>()?)
                            .context("Карта от 0 до 5")?,
                    )
                }
                "--difficulty" => {
                    options.setup.difficulty = match value()?.as_str() {
                        "0" => Difficulty::Easy,
                        "1" => Difficulty::Medium,
                        "2" => Difficulty::Expert,
                        _ => bail!("Сложность от 0 до 2"),
                    }
                }
                "--host-ip" | "--host-first-client" => {
                    ensure!(
                        options.leader == Leadership::Local,
                        "Выберите один способ назначения ведущего"
                    );
                    options.leader = if key == "--host-ip" {
                        Leadership::Host(value()?.parse().context("IP ведущего")?)
                    } else {
                        Leadership::FirstClient
                    };
                }
                _ => bail!("Неизвестный параметр {key}\n{HELP}"),
            }
        }
        let mode = mode.unwrap_or_else(|| {
            map.map_or(Mode::Assault, |m| Mode::required_by(m).unwrap_or_default())
        });
        let selected = mode.map_for(map.unwrap_or(Map::Courtyard));
        ensure!(
            map.is_none_or(|m| m == selected),
            "Режим и карта несовместимы"
        );
        ensure!(
            options.setup.bots <= mode.max_bots(),
            "Допустимо не более {} ботов",
            mode.max_bots()
        );
        options.setup.map = selected;
        options.setup.mode = mode;
        Ok(options)
    }

    fn listen(&self) -> Result<Server> {
        let ip = self.bind.unwrap_or(Ipv4Addr::UNSPECIFIED.into());
        let seed = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos() as u64;
        let bind = |port| Server::bind(SocketAddr::new(ip, port), self.setup, seed, self.leader);
        if let Some(port) = self.port {
            return bind(port).with_context(|| format!("Не удалось открыть UDP {port}"));
        }
        for port in DEFAULT_PORT..DEFAULT_PORT + 10 {
            match bind(port) {
                Ok(server) => return Ok(server),
                Err(e)
                    if e.downcast_ref::<io::Error>()
                        .is_some_and(|e| e.kind() == io::ErrorKind::AddrInUse) => {}
                Err(e) => return Err(e),
            }
        }
        bind(0)
    }
}

fn main() -> Result<()> {
    if std::env::args()
        .skip(1)
        .any(|key| key == "--help" || key == "-h")
    {
        println!("{HELP}");
        return Ok(());
    }
    let options = Options::parse(std::env::args().skip(1))?;
    let server = options.listen()?;
    println!("Сервер готов. UDP {}", server.address());
    println!(
        "{} · {} · ботов {}",
        options.setup.mode.title(),
        options.setup.map.title(),
        options.setup.bots
    );
    println!(
        "Для старта ведущий выбирает Esc → Начать матч. Для остановки сервера нажмите Ctrl+C."
    );
    io::stdout().flush()?;
    let (_owner, stop) = mpsc::channel();
    server.run(stop)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn parse(text: &str) -> Result<Options> {
        Options::parse(text.split_whitespace().map(str::to_owned))
    }

    #[test]
    fn original_defaults_dedicated_maps_and_leader_policy() {
        let defaults = parse("").unwrap();
        assert_eq!(defaults.setup.mode, Mode::Assault);
        assert_eq!(defaults.setup.map, Map::District);
        assert_eq!(defaults.setup.bots, 0);
        assert_eq!(defaults.leader, Leadership::Local);
        let config = parse("--server --map 1 --bind ::1 --port 0 --host-ip ::1").unwrap();
        assert_eq!(config.setup.mode, Mode::Deathmatch);
        assert_eq!(config.leader, Leadership::Host("::1".parse().unwrap()));
        assert_eq!(
            parse("--mode 5 --bots 19").unwrap().setup.map,
            Map::Outskirts
        );
        for bad in [
            "--mode 6",
            "--mode 3 --map 0",
            "--bots 10",
            "--bind invalid",
            "--port 65536",
            "--host-first-client --host-ip ::1",
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }
}
