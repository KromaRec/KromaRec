use rusqlite::{Connection, OpenFlags};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    env, fs,
    io::{Read, Write},
    net::{SocketAddr, TcpStream},
    os::unix::fs::{DirBuilderExt, PermissionsExt},
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
pub type Values = BTreeMap<String, String>;

fn parse(input: &str) -> Result<Values> {
    let mut values = Values::new();
    for (n, line) in input.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let invalid = || {
            format!(
                "invalid assignment or unsupported shell syntax at line {}",
                n + 1
            )
        };
        let (key, raw) = line
            .strip_prefix("export ")
            .unwrap_or(line)
            .split_once('=')
            .ok_or_else(invalid)?;
        let key = key.trim();
        if !key.starts_with("KROMAREC_")
            || !key
                .bytes()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == b'_')
            || raw.contains('\0')
        {
            return Err(invalid().into());
        }
        let raw = raw.trim();
        let value = if raw.starts_with(['\'', '"']) {
            let quote = raw.as_bytes()[0] as char;
            let (inner, rest) = raw[1..].split_once(quote).ok_or_else(invalid)?;
            if !rest.trim().is_empty() && !rest.trim().starts_with('#') {
                return Err(invalid().into());
            }
            if quote == '"' && inner.contains(['$', '`', '\\']) {
                return Err(invalid().into());
            }
            inner
        } else {
            let end = raw.find(char::is_whitespace).unwrap_or(raw.len());
            let rest = raw[end..].trim();
            let v = &raw[..end];
            if (!rest.is_empty() && !rest.starts_with('#'))
                || v.contains(['$', '`', ';', '|', '&', '<', '>', '\\', '\'', '"', '(', ')'])
                || v.starts_with('~')
            {
                return Err(invalid().into());
            }
            v
        };
        if values.insert(key.into(), value.into()).is_some() {
            return Err(format!("duplicate setting at line {}", n + 1).into());
        }
    }
    Ok(values)
}

pub struct Options {
    pub cmd: String,
    pub values: Values,
    pub file: Option<PathBuf>,
}
pub fn load() -> Result<Option<Options>> {
    let mut cmd = None;
    let mut file = None;
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--version" | "-V" => {
                println!("KromaRec {}", env!("CARGO_PKG_VERSION"));
                return Ok(None);
            }
            "--help" | "-h" => {
                println!(
                    "kromarec [start|check-config|status|doctor|backup|routes|--version] [--config FILE]\nEnvironment overrides one file: explicit path, /etc/kromarec/server.env, config/server.env, server.env. Relative paths use the working directory."
                );
                return Ok(None);
            }
            "--config" if file.is_none() => {
                file = Some(PathBuf::from(
                    args.next().ok_or("--config requires a path")?,
                ))
            }
            "start" | "check-config" | "status" | "backup" | "doctor" | "routes"
                if cmd.is_none() =>
            {
                cmd = Some(arg)
            }
            _ => return Err("invalid or duplicate argument, see --help".into()),
        }
    }
    let cmd = cmd.unwrap_or_else(|| "start".into());
    if cmd == "routes" {
        println!("ns\tGET\t/kromarec/status\tlocal");
        for row in include_str!("../compat/route-status.tsv").lines().skip(1) {
            let mut fields = row.split('\t');
            let (Some(host), Some(method), Some(path), Some(state)) =
                (fields.next(), fields.next(), fields.next(), fields.nth(2))
            else {
                continue;
            };
            if state != "not yet implemented" {
                println!("{host}\t{method}\t{path}\t{state}")
            }
        }
        return Ok(None);
    }
    if file.is_none() {
        for p in [
            "/etc/kromarec/server.env",
            "config/server.env",
            "server.env",
        ] {
            match fs::symlink_metadata(p) {
                Ok(_) => {
                    file = Some(p.into());
                    break;
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                Err(e) => return Err(e.into()),
            }
        }
    }
    let mut values = Values::new();
    if let Some(path) = &file {
        let meta = fs::metadata(path)
            .map_err(|e| format!("cannot read configuration {}: {e}", path.display()))?;
        if !meta.is_file() || meta.len() > 65536 {
            return Err("expected regular configuration file up to 64 KiB".into());
        }
        if meta.permissions().mode() & 0o027 != 0 {
            eprintln!("Warning: restrict configuration permissions to 0600 or 0640")
        }
        values = parse(&fs::read_to_string(path)?)?;
    }
    for (k, v) in env::vars_os() {
        if k.as_encoded_bytes().starts_with(b"KROMAREC_") {
            values.insert(
                k.into_string().map_err(|_| "invalid setting name")?,
                v.into_string().map_err(|_| "invalid UTF-8 in setting")?,
            );
        }
    }
    Ok(Some(Options { cmd, values, file }))
}

fn readonly(path: &Path) -> Result<Connection> {
    let db = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    db.busy_timeout(Duration::from_secs(3))?;
    Ok(db)
}
fn verify(db: &Connection) -> Result<i64> {
    let version = db.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))?;
    if !(1..=11).contains(&version)
        || db.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0))? != "ok"
        || db.prepare("PRAGMA foreign_key_check")?.exists([])?
        || !db
            .prepare("SELECT 1 FROM sqlite_master WHERE type='table' AND name='player_settings'")?
            .exists([])?
    {
        return Err("unexpected schema or SQLite integrity failure".into());
    }
    Ok(version)
}
fn checksum(path: &Path) -> Result<String> {
    let mut hash = Sha256::new();
    std::io::copy(&mut fs::File::open(path)?, &mut hash)?;
    Ok(format!("{:x}", hash.finalize()))
}
pub fn backup(path: &Path) -> Result<()> {
    let db = readonly(path)?;
    let dir = path.with_file_name(format!(
        "kromarec-backup-{}",
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
    ));
    fs::DirBuilder::new().mode(0o700).create(&dir)?;
    let target = dir.join("snapshot.sqlite3");
    let mut dest = Connection::open(&target)?;
    fs::set_permissions(&target, fs::Permissions::from_mode(0o600))?;
    {
        use rusqlite::backup::{Backup, StepResult};
        let copy = Backup::new(&db, &mut dest)?;
        let deadline = std::time::Instant::now() + Duration::from_secs(120);
        let mut retries = 0;
        loop {
            if std::time::Instant::now() > deadline {
                return Err("backup time limit exceeded".into());
            }
            match copy.step(256)? {
                StepResult::Done => break,
                StepResult::More => continue,
                StepResult::Busy | StepResult::Locked if retries < 50 => {
                    retries += 1;
                    std::thread::sleep(Duration::from_millis(50))
                }
                _ => return Err("snapshot could not complete".into()),
            }
        }
    }
    dest.close().map_err(|(_, e)| e)?;
    let version = verify(&readonly(&target)?)?;
    let sum = checksum(&target)?;
    let manifest = dir.join("SHA256SUMS");
    fs::write(&manifest, format!("{sum}  snapshot.sqlite3\n"))?;
    if fs::read_to_string(manifest)? != format!("{}  snapshot.sqlite3\n", checksum(&target)?) {
        return Err("backup checksum mismatch".into());
    }
    println!("Verified schema {version} backup {}", dir.display());
    Ok(())
}
fn probe(addr: SocketAddr, host: &str, scheme: &str) -> Result<String> {
    let t = Duration::from_secs(2);
    let mut socket = TcpStream::connect_timeout(&addr, t)?;
    socket.set_read_timeout(Some(t))?;
    socket.set_write_timeout(Some(t))?;
    let proto = if scheme == "https" {
        "X-Forwarded-Proto: https\r\n"
    } else {
        ""
    };
    write!(
        socket,
        "GET /kromarec/status HTTP/1.0\r\nHost: {host}\r\n{proto}Connection: close\r\n\r\n"
    )?;
    let mut data = String::new();
    socket.take(8192).read_to_string(&mut data)?;
    let (headers, body) = data.split_once("\r\n\r\n").ok_or("invalid status reply")?;
    let status: serde_json::Value = serde_json::from_str(body)?;
    if !headers.starts_with("HTTP/1.0 200 ") && !headers.starts_with("HTTP/1.1 200 ")
        || status["service"] != "kromarec"
    {
        return Err("unexpected service".into());
    }
    let version = status["version"]
        .as_str()
        .filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit() || b == b'.'))
        .ok_or("missing version")?;
    Ok(version.into())
}
pub fn diagnose(
    doctor: bool,
    addr: SocketAddr,
    host: &str,
    path: &Path,
    gate: Option<SocketAddr>,
    network: crate::network::Network,
) -> Result<()> {
    let running = probe(addr, host, network.scheme);
    match &running {
        Ok(version) => println!("running KromaRec {version} at {addr}"),
        Err(_) => eprintln!("KromaRec unavailable or unexpected HTTP service at {addr}"),
    }
    if doctor {
        let db = readonly(path).and_then(|db| verify(&db));
        match &db {
            Ok(v) => println!("SQLite schema {v} integrity OK"),
            Err(_) => eprintln!("SQLite unavailable or invalid"),
        }
        if !addr.ip().is_loopback() {
            eprintln!("Warning: HTTP reachable beyond loopback, review firewall")
        }
        if let Some(g) = gate {
            println!(
                "Photon gate {g} TCP reachable={}",
                TcpStream::connect_timeout(&g, Duration::from_secs(1)).is_ok()
            )
        } else {
            eprintln!("Photon gate disabled")
        }
        for (proto, ports) in [
            ("tcp", &[network.port][..]),
            ("udp", &[5058, 5055, 5056][..]),
        ] {
            let rows: Vec<_> = [proto, &format!("{proto}6")]
                .iter()
                .filter_map(|p| fs::read_to_string(format!("/proc/net/{p}")).ok())
                .collect();
            for p in ports {
                let suffix = format!(":{p:04X}");
                let bound = rows.iter().any(|data| {
                    data.lines().any(|line| {
                        let mut f = line.split_whitespace();
                        f.nth(1).is_some_and(|s| s.ends_with(&suffix))
                            && (proto == "udp" || f.nth(1) == Some("0A"))
                    })
                });
                println!("{proto}/{p} local socket observed={bound}");
            }
        }
        println!(
            "Check DNS and connectivity from Windows: {}://{host}{}/",
            network.scheme,
            network.suffix()
        );
        db?;
    }
    running
        .map(|_| ())
        .map_err(|_| "status check failed".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn env_literals() {
        let v=parse(" # example\r\nexport KROMAREC_DOMAIN='rec.test' # note\nKROMAREC_DB=\"a b\"\nKROMAREC_X=a#b").unwrap();
        assert_eq!(v["KROMAREC_DB"], "a b");
        assert_eq!(v["KROMAREC_X"], "a#b");
    }
    #[test]
    fn reject_shell() {
        for x in [
            "$(id)",
            "`id`",
            "$PWD/test",
            "abc;rm",
            "\"unterminated",
            "a\nKROMAREC_DB=b",
        ] {
            assert!(parse(&format!("KROMAREC_DB={x}")).is_err())
        }
    }
}
