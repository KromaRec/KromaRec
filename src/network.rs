use axum::http::HeaderMap;
use std::net::{IpAddr, SocketAddr};

#[derive(Clone, Copy)]
pub struct Network {
    pub scheme: &'static str,
    pub port: u16,
    pub client: Option<IpAddr>,
    strict: bool,
}

impl Network {
    pub fn parse(env: &crate::admin::Values, bind: SocketAddr) -> crate::admin::Result<Self> {
        let mode = env.get("KROMAREC_NETWORK_MODE").map(String::as_str);
        let peer = env.get("KROMAREC_HTTP_CLIENT");
        if bind.port() == 0 {
            return Err("select a nonzero backend port".into());
        }
        let (scheme, port, client) = match mode {
            Some("local-http") => {
                let client = match (bind.ip(), peer) {
                    (ip, None) if ip.is_loopback() => None,
                    (IpAddr::V4(ip), Some(value)) if ip.is_private() => {
                        let remote = value.parse::<std::net::Ipv4Addr>()?;
                        if !remote.is_private() || remote == ip {
                            return Err("expected a separate private HTTP client IP".into());
                        }
                        Some(IpAddr::V4(remote))
                    }
                    _ => return Err(
                        "local-http requires loopback or private IPv4 with KROMAREC_HTTP_CLIENT"
                            .into(),
                    ),
                };
                ("http", bind.port(), client)
            }
            None | Some("https-proxy") => {
                if !bind.ip().is_loopback() || peer.is_some() {
                    return Err("HTTPS proxy requires loopback without KROMAREC_HTTP_CLIENT".into());
                }
                let port = env
                    .get("KROMAREC_HTTPS_PORT")
                    .map_or("443", String::as_str)
                    .parse::<u16>()
                    .ok()
                    .filter(|p| *p != 0)
                    .ok_or("invalid KROMAREC_HTTPS_PORT")?;
                ("https", port, None)
            }
            _ => return Err("expected local-http or https-proxy".into()),
        };
        Ok(Self {
            scheme,
            port,
            client,
            strict: mode.is_some(),
        })
    }

    pub fn allows(&self, headers: &HeaderMap) -> bool {
        // Only a same-machine proxy can supply a scheme. Never derive origins or identity
        // from client-controlled forwarding headers.
        let mut values = headers.get_all("x-forwarded-proto").iter();
        if self.scheme == "http" {
            return values.next().is_none()
                && !headers.contains_key("forwarded")
                && !headers.contains_key("x-forwarded-for")
                && !headers.contains_key("x-forwarded-host");
        }
        match values.next() {
            None => !self.strict, // Existing loopback clients with no mode configured.
            Some(v) => v.as_bytes().eq_ignore_ascii_case(b"https") && values.next().is_none(),
        }
    }

    pub fn suffix(&self) -> String {
        match (self.scheme, self.port) {
            ("http", 80) | ("https", 443) => String::new(),
            _ => format!(":{}", self.port),
        }
    }
}
