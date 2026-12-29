//! Invitations accepted by Networking/address.gd. Parsing does no DNS or I/O.
use anyhow::{Result, ensure};
use std::fmt;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, ToSocketAddrs};

pub const DEFAULT_PORT: u16 = 28998;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Address {
    pub host: String,
    pub port: u16,
}

impl Address {
    pub fn parse(raw: &str, default_port: u16) -> Result<Self> {
        let raw = raw.trim();
        let (host, port) = if let Some(ip) = raw.strip_prefix('[') {
            let Some((ip, tail)) = ip.split_once(']') else {
                anyhow::bail!("Неверный адрес IPv6");
            };
            ensure!(ip.parse::<Ipv6Addr>().is_ok(), "Неверный адрес IPv6");
            ensure!(tail.is_empty() || tail.starts_with(':'), "Неверный порт");
            (ip, tail.strip_prefix(':'))
        } else if raw.matches(':').count() == 1 {
            let (host, port) = raw.split_once(':').unwrap();
            (host.trim(), Some(port.trim()))
        } else {
            (raw, None)
        };
        let port = match port {
            Some(s) => s.parse::<u16>().ok().filter(|&v| v != 0),
            None => (default_port != 0).then_some(default_port),
        }
        .ok_or_else(|| anyhow::anyhow!("Порт должен быть от 1 до 65535"))?;
        let valid = match host.parse::<IpAddr>() {
            Ok(ip) => !ip.is_unspecified() && ip != Ipv4Addr::BROADCAST && !ip.is_multicast(),
            Err(_) => {
                host.len() <= 253
                    && !host.bytes().all(|c| c.is_ascii_digit() || c == b'.')
                    && host.split('.').all(|part| {
                        (1..=63).contains(&part.len())
                            && !part.starts_with('-')
                            && !part.ends_with('-')
                            && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
                    })
            }
        };
        ensure!(valid, "Неверный адрес сервера");
        Ok(Self {
            host: host.to_owned(),
            port,
        })
    }
}

impl fmt::Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.host.contains(':') {
            write!(f, "[{}]:{}", self.host, self.port)
        } else {
            write!(f, "{}:{}", self.host, self.port)
        }
    }
}

impl ToSocketAddrs for Address {
    type Iter = <(&'static str, u16) as ToSocketAddrs>::Iter;

    fn to_socket_addrs(&self) -> std::io::Result<Self::Iter> {
        (self.host.as_str(), self.port).to_socket_addrs()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accept_invitations_and_reject_invalid_addresses_without_dns() {
        for (text, port, expected) in [
            (" 192.168.1.3:32781 ", DEFAULT_PORT, "192.168.1.3:32781"),
            ("[::1]:28998", 0, "[::1]:28998"),
            ("::1", DEFAULT_PORT, "[::1]:28998"),
            ("game.example", 123, "game.example:123"),
            ("  localhost : 3524 ", 0, "localhost:3524"),
        ] {
            let endpoint = Address::parse(text, port).unwrap();
            assert_eq!(endpoint.to_string(), expected);
            assert_eq!(Address::parse(&endpoint.to_string(), 0).unwrap(), endpoint);
        }
        for raw in [
            "",
            "0.0.0.0",
            "::",
            "255.255.255.255",
            "999.1.1.1",
            "127.0.0.1:0",
            "127.0.0.1:65536",
            "1.2.3.4:",
            "http://localhost",
            "foo bar",
            "[::1]x",
            "[::1",
            "[abc]",
            "-foo.net",
            "a..b",
            "127.0.0.1:-1",
            "a.123-",
            "192.168.1",
        ] {
            assert!(Address::parse(raw, DEFAULT_PORT).is_err(), "{raw}");
        }
    }
}
