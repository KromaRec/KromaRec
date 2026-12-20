#![recursion_limit = "256"]
mod accounts;
mod admin;
mod assets;
mod auth;
mod avatar;
mod bootstrap;
mod catalogue;
mod live;
mod network;
mod notify;
mod photon_gate;
mod presence;
mod rooms;
mod sessions;
mod settings;
mod social;

use axum::{
    body::Body,
    extract::State,
    http::{Method, Request, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde_json::json;
use std::{env, io, path::PathBuf, sync::Arc, time::Duration};
use tokio::net::{TcpListener, TcpStream};

struct App {
    network: network::Network,
    domain: String,
    discovery: axum::body::Bytes,
    config: axum::body::Bytes,
    aliases: std::collections::BTreeMap<String, String>,
    assets: PathBuf,
    settings: Option<Arc<settings::Store>>,
    signup: bool,
    trace_startup: bool,
    photon: Arc<sessions::Photon>,
    hub: Arc<notify::Hub>,
}

fn json_body(status: StatusCode, body: impl Into<Body>) -> Response {
    (
        status,
        [(header::CONTENT_TYPE, "application/json")],
        body.into(),
    )
        .into_response()
}

fn not_found() -> Response {
    json_body(
        StatusCode::NOT_FOUND,
        r#"{"success":false,"error":{"message":"not found"}}"#,
    )
}

async fn dispatch(State(app): State<Arc<App>>, request: Request<Body>) -> Response {
    if !app.network.allows(request.headers()) {
        if app.trace_startup {
            eprintln!("startup network rejected-forwarding 403");
        }
        return StatusCode::FORBIDDEN.into_response();
    }
    let authority = request.headers().get(header::HOST).and_then(|value| {
        value
            .to_str()
            .ok()?
            .parse::<axum::http::uri::Authority>()
            .ok()
    });
    if authority.as_ref().is_none_or(|a| a.as_str().contains('@'))
        || request.headers().get_all(header::HOST).iter().count() != 1
    {
        if app.trace_startup {
            eprintln!("startup network invalid-host 400");
        }
        return StatusCode::BAD_REQUEST.into_response();
    }
    let host = authority.as_ref().map(|a| a.host().to_ascii_lowercase());
    let host = host.as_deref().unwrap_or_default();
    let service = if host == app.domain {
        ""
    } else if let Some(subdomain) = host
        .strip_suffix(&app.domain)
        .and_then(|s| s.strip_suffix('.'))
    {
        subdomain
    } else {
        if app.trace_startup {
            eprintln!("startup network wrong-domain 404");
        }
        return not_found();
    };
    let service = if service.is_empty() {
        ""
    } else if let Some(value) = app.aliases.get(service) {
        value.as_str()
    } else {
        if app.trace_startup {
            eprintln!("startup network unknown-service 404");
        }
        return not_found();
    };
    // Reference directory entries only. Never dispatch or log analytics uploads.
    if matches!(service, "gamelogs" | "datacollection" | "bugreporting") {
        return not_found();
    }
    let method = request.method().clone();
    let head = method == Method::HEAD;
    let verb = if head { &Method::GET } else { &method };
    let path = request.uri().path();
    let trace = app
        .trace_startup
        .then(|| bootstrap::trace_label(service, path));
    let mut response = match (service, verb, path) {
        ("ns",&Method::GET,"/kromarec/status")=>json_body(StatusCode::OK, json!({"service":"kromarec","version":env!("CARGO_PKG_VERSION"),"client":"20230414","database":app.settings.is_some()}).to_string()),
        ("ns",_, "/kromarec/status")=>StatusCode::METHOD_NOT_ALLOWED.into_response(),
        ("" | "ns", &Method::GET, "/") => {
            let mut response = json_body(StatusCode::OK, app.discovery.clone());
            response.headers_mut().insert(header::CACHE_CONTROL, header::HeaderValue::from_static("no-store"));
            response
        },
        ("discovery", &Method::GET, "/sections/bulk") => catalogue::sections(request.uri()),
        ("commerce", &Method::GET, "/purchase/v1/hasspentmoney") => {
            json_body(StatusCode::OK, "false")
        }
        ("ai", &Method::GET, "/gameai/user/access") => {
            catalogue::account_feature(&app, request.headers(), None).await
        }
        ("api", &Method::GET, path) if catalogue::segment(path, "/iam/me/channels/").is_some() => {
            json_body(StatusCode::OK, "[]")
        }
        ("cards", &Method::GET, path)
            if catalogue::segment(path, "/iam/me/channels/").is_some() =>
        {
            catalogue::account_feature(
                &app,
                request.headers(),
                catalogue::segment(path, "/iam/me/channels/"),
            )
            .await
        }
        ("lists", &Method::GET, "/curatedlists") => catalogue::list(&app, request.uri()).await,
        ("studio", &Method::GET, "/cloud-builds") => catalogue::build(&app, request.uri()).await,
        ("clubs", &Method::GET, path) if catalogue::segment(path, "/club/").is_some() => {
            catalogue::club(&app, &path["/club/".len()..]).await
        }
        ("roomcomments", &Method::GET, path)
            if catalogue::segment(path, "/comments/get/").is_some() =>
        {
            catalogue::comments(&app, &path["/comments/get/".len()..], request.uri()).await
        }
        ("discovery", &Method::GET, "/") => {
            json_body(StatusCode::OK, r#"{"service":"discovery","status":"ok"}"#)
        }
        ("ai" | "chat" | "commerce" | "img" | "roomcomments" | "rooms", &Method::GET, "/") => {
            json_body(
                StatusCode::OK,
                format!(r#"{{"service":"{service}","status":"ok"}}"#),
            )
        }
        (
            "cards"
            | "leaderboard"
            | "link"
            | "lists"
            | "moderation"
            | "platformnotifications"
            | "storage"
            | "studio",
            &Method::GET,
            "/",
        ) => "hello, world!".into_response(),
        ("moderation", &Method::GET, "/voice/config") => {
            json_body(StatusCode::OK, r#"{"AccountId":"","ApiKey":""}"#)
        }
        ("playersettings", &Method::GET, "/") => json_body(
            StatusCode::OK,
            r#"{"service":"playersettings","status":"ok"}"#,
        ),
        ("playersettings", &Method::GET | &Method::PUT | &Method::DELETE, "/playersettings") => {
            match &app.settings {
                Some(store) => store.handle(request, head).await,
                None => StatusCode::UNAUTHORIZED.into_response(),
            }
        }
        ("accounts", &Method::GET, "/") => {
            json_body(StatusCode::OK, r#"{"service":"accounts","status":"ok"}"#)
        }
        ("econ", &Method::GET, "/api/avatar/v1/defaultunlocked") => json_body(
            StatusCode::OK,
            include_str!("../compat/avatar/default-avatar-items.json"),
        ),
        ("econ", &Method::GET, "/api/avatar/v1/defaultbaseavataritems") => json_body(
            StatusCode::OK,
            include_str!("../compat/avatar/default-base-avatar-items.json"),
        ),
        ("econ", &Method::GET, "/api/avatar/v2") => {
            avatar::serve(app.settings.as_deref(), request, avatar::Action::Own).await
        }
        ("econ", &Method::POST, "/api/avatar/v2/set") => {
            avatar::serve(app.settings.as_deref(), request, avatar::Action::Set).await
        }
        ("econ", &Method::GET, path)
            if path.strip_prefix("/api/avatar/v2/").is_some_and(|id| {
                !id.is_empty() && !id.contains('/') && !matches!(id, "gifts" | "set")
            }) =>
        {
            avatar::public(app.settings.as_deref(), &path["/api/avatar/v2/".len()..]).await
        }
        ("econ", &Method::GET, "/api/avatar/v3/saved")
        | ("api", &Method::GET, "/outfits/me/saved") => {
            avatar::serve(app.settings.as_deref(), request, avatar::Action::Saved).await
        }
        ("api", &Method::GET, "/outfits/me") => {
            avatar::serve(
                app.settings.as_deref(),
                request,
                avatar::Action::CurrentOutfit,
            )
            .await
        }
        ("econ", &Method::POST, "/api/avatar/v3/saved/set" | "/api/avatar/v4/saved/set") => {
            let echo = path == "/api/avatar/v3/saved/set";
            avatar::serve(
                app.settings.as_deref(),
                request,
                avatar::Action::SaveSlot { echo },
            )
            .await
        }
        ("accounts", _, path) if path.starts_with("/account/") => match &app.settings {
            Some(store) => {
                accounts::serve(store, request, verb.clone(), app.signup, &app.hub).await
            }
            None => StatusCode::SERVICE_UNAVAILABLE.into_response(),
        },
        ("rooms", _, _) => {
            rooms::serve(app.settings.as_deref(), &app.hub, request, verb.clone()).await
        }
        ("match",&Method::GET,"/player/qos")=>{
            let probes:Vec<_>=app.photon.qos.iter().map(|addr|json!({"id":app.photon.region,"address":addr.to_string()})).collect();
            json_body(StatusCode::OK,json!(probes).to_string())
        }
        ("match",_, "/player/qos")=>StatusCode::METHOD_NOT_ALLOWED.into_response(),
        ("match", &Method::PUT, "/player/photonregionpings" | "/player/gameserverregionpings") => {
            StatusCode::OK.into_response()
        }
        ("match", _, _) => {
            sessions::serve(
                app.settings.as_deref(),
                app.photon.clone(),
                app.trace_startup,
                &app.hub,
                request,
            )
            .await
        }
        ("notify", _, _) => notify::serve(app.settings.as_deref(), app.hub.clone(), request).await,
        ("auth", &Method::GET | &Method::POST, path)
            if path
                .strip_prefix("/cachedlogin/forplatformid/")
                .is_some_and(|suffix| {
                    suffix.split_once('/').is_some_and(|(platform, id)| {
                        !platform.is_empty() && !id.is_empty() && !id.contains('/')
                    })
                }) =>
        {
            // This deployment has no platform links. The picker must see an empty
            // array for an unlinked identity so the client can choose manual login.
            json_body(StatusCode::OK, "[]")
        }
        ("auth", &Method::POST, "/account/me/changepassword") => match &app.settings {
            Some(store) => auth::change_password(store, request).await,
            None => StatusCode::UNAUTHORIZED.into_response(),
        },
        ("auth", &Method::POST, "/connect/token") => match &app.settings {
            Some(store) => auth::token(store, request, app.signup).await,
            None => StatusCode::SERVICE_UNAVAILABLE.into_response(),
        },
        ("api", _, path)
            if path.starts_with("/api/relationships/")
                || matches!(
                    path,
                    "/api/messages/v2/get"
                        | "/api/messages/v3/delete"
                        | "/api/messages/v1/friendOnlineStatus"
                ) =>
        {
            match &app.settings {
                Some(store) => social::serve(store, request, verb).await,
                None => StatusCode::UNAUTHORIZED.into_response(),
            }
        }
        ("api", &Method::POST, "/api/gamesight/event" | "/api/gamesight/event/") => {
            bootstrap::gamesight(request.into_body()).await.into_response()
        }
        ("api" | "accounts", _, _) => bootstrap::serve(&app, service, verb, request.uri()),
        ("cdn", &Method::GET, _) => assets::serve(&app.assets, request, head).await,
        _ => not_found(),
    };
    if let Some((service, route)) = trace {
        let method = match method {
            Method::GET => "GET",
            Method::POST => "POST",
            Method::HEAD => "HEAD",
            _ => "OTHER",
        };
        eprintln!(
            "startup {service} {method} {route} {}",
            response.status().as_u16()
        );
    }
    if head {
        *response.body_mut() = Body::empty();
    }
    response
}

struct BoundedListener {
    client: Option<std::net::IpAddr>,
    tcp: TcpListener,
    permits: Arc<tokio::sync::Semaphore>,
}

struct Connection {
    tcp: TcpStream,
    _permit: tokio::sync::OwnedSemaphorePermit,
}

impl tokio::io::AsyncRead for Connection {
    fn poll_read(
        mut self: std::pin::Pin<&mut Self>,
        context: &mut std::task::Context<'_>,
        buffer: &mut tokio::io::ReadBuf<'_>,
    ) -> std::task::Poll<io::Result<()>> {
        std::pin::Pin::new(&mut self.tcp).poll_read(context, buffer)
    }
}

impl tokio::io::AsyncWrite for Connection {
    fn poll_write(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
        bytes: &[u8],
    ) -> std::task::Poll<io::Result<usize>> {
        std::pin::Pin::new(&mut self.tcp).poll_write(cx, bytes)
    }

    fn poll_flush(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<io::Result<()>> {
        std::pin::Pin::new(&mut self.tcp).poll_flush(cx)
    }

    fn poll_shutdown(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<io::Result<()>> {
        std::pin::Pin::new(&mut self.tcp).poll_shutdown(cx)
    }
}

impl axum::serve::Listener for BoundedListener {
    type Io = Connection;
    type Addr = std::net::SocketAddr;

    async fn accept(&mut self) -> (Self::Io, Self::Addr) {
        let permit = self
            .permits
            .clone()
            .acquire_owned()
            .await
            .expect("semaphore remains open");
        let (tcp, addr) = loop {
            let (socket, peer) = axum::serve::Listener::accept(&mut self.tcp).await;
            if let Some(client) = self.client {
                // Permit the LAN test PC and the server's own status probe.
                if peer.ip() != client
                    && self.tcp.local_addr().map(|a| a.ip()).ok() != Some(peer.ip())
                {
                    continue;
                }
            }
            break (socket, peer);
        };
        (
            Connection {
                tcp,
                _permit: permit,
            },
            addr,
        )
    }

    fn local_addr(&self) -> io::Result<Self::Addr> {
        self.tcp.local_addr()
    }
}

async fn stop() {
    let mut terminate = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        .expect("install SIGTERM handler");
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {},
        _ = terminate.recv() => {},
    }
}

fn valid_domain(domain: &str) -> bool {
    domain.len() <= 220
        && domain.split('.').all(|part| {
            !part.is_empty()
                && part.len() <= 63
                && !part.starts_with('-')
                && !part.ends_with('-')
                && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let Some(options) = admin::load()? else {
        return Ok(());
    };
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .max_blocking_threads(4)
        .thread_keep_alive(Duration::from_secs(10))
        .build()?
        .block_on(run(options))
}

async fn run(options: admin::Options) -> admin::Result<()> {
    let env = options.values;
    let get = |key: &str, default: &str| {
        env.get(key)
            .map_or_else(|| default.to_owned(), Clone::clone)
    };
    let domain = get("KROMAREC_DOMAIN", "rec.test").to_ascii_lowercase();
    let bind = get("KROMAREC_BIND", "127.0.0.1:8080")
        .parse::<std::net::SocketAddr>()
        .map_err(|_| "invalid KROMAREC_BIND, expected IP:port")?;
    let network = network::Network::parse(&env, bind)?;
    let scheme = network.scheme;
    let port = network.port;
    let suffix = network.suffix();
    if !valid_domain(&domain) {
        return Err("KROMAREC_DOMAIN must be a DNS name without a scheme or port".into());
    }
    let overrides = get("KROMAREC_SUBDOMAINS", "{}");
    let overrides: std::collections::BTreeMap<String, String> =
        serde_json::from_str(&overrides).map_err(|_| "invalid KROMAREC_SUBDOMAINS JSON")?;
    if overrides.values().any(|value| !valid_domain(value)) {
        return Err(
            "KROMAREC_SUBDOMAINS values must be DNS names relative to KROMAREC_DOMAIN".into(),
        );
    }
    let services: std::collections::BTreeMap<String, String> =
        serde_json::from_str(include_str!("../compat/service-hosts.json"))?;
    if overrides
        .keys()
        .any(|name| name != "ns" && !services.values().any(|v| v == name))
    {
        return Err("unknown KROMAREC_SUBDOMAINS service".into());
    }
    let profile = get("KROMAREC_DISCOVERY_PROFILE", "minimal");
    if !matches!(profile.as_str(), "minimal" | "recflare") {
        return Err("KROMAREC_DISCOVERY_PROFILE must be minimal or recflare".into());
    }
    let mut aliases = std::collections::BTreeMap::new();
    let mut discovery = serde_json::Map::new();
    for (label, sub) in services.into_iter().chain([("".into(), "ns".into())]) {
        if profile == "minimal" && matches!(
            label.as_str(),
            "DataCollection" | "BugReporting" | "GameLogs"
        ) {
            continue;
        }
        let host = overrides.get(&sub).unwrap_or(&sub).to_ascii_lowercase();
        if host.len() + 1 + domain.len() > 253 {
            return Err(format!("DNS name too long for service {sub}").into());
        }
        if !label.is_empty() {
            discovery.insert(label, json!(format!("{scheme}://{host}.{domain}{suffix}")));
        }
        // The reference explicitly allows Moderation to use the API worker.
        // Leave the API router as the sole owner of that hostname.
        if sub == "moderation"
            && overrides.get("api").map_or("api", String::as_str).eq_ignore_ascii_case(&host)
        {
            continue;
        }
        if aliases.insert(host, sub).is_some() {
            return Err("multiple services resolve to the same subdomain".into());
        }
    }
    // Keep older deployments usable, but identify origin sets that cannot
    // pass Patch 0.7.6 ServiceDirectory.ReadBytes before any login attempt.
    if !domain.contains('.') || aliases.keys().any(|label| label.contains('.')) {
        eprintln!("warning: Patch 0.7.6 requires a multi-label domain and single-label service aliases");
    }
    if scheme == "http" && !domain.ends_with(".test") {
        eprintln!("warning: Patch 0.7.6 requires a .test suffix for local HTTP service origins");
    }
    let cap = get("KROMAREC_MAX_CONNECTIONS", "128")
        .parse::<usize>()
        .map_err(|_| "invalid KROMAREC_MAX_CONNECTIONS")?;
    let path = PathBuf::from(get("KROMAREC_DB", "kromarec.sqlite3"));
    if path.as_os_str().is_empty() || path.is_dir() || path.to_string_lossy().starts_with("file:") {
        return Err("invalid KROMAREC_DB".into());
    }
    if options.cmd == "backup" {
        return admin::backup(&path);
    }
    let secret = env
        .get("KROMAREC_JWT_SECRET")
        .ok_or("KROMAREC_DB requires KROMAREC_JWT_SECRET")?;
    if secret.trim().len() < 32 {
        return Err("KROMAREC_JWT_SECRET must contain at least 32 bytes".into());
    }
    for k in ["KROMAREC_PASSWORD_SIGNUP", "KROMAREC_TRACE_STARTUP"] {
        if env.get(k).is_some_and(|v| v != "true" && v != "false") {
            return Err(format!("{k} requires true or false").into());
        }
    }
    let photon = Arc::new(sessions::Photon::from_config(&env));
    if env.contains_key("KROMAREC_QOS_ADDR")
        && photon
            .qos
            .is_none_or(|a| a.port() == 0 || a.ip().is_unspecified())
    {
        return Err("invalid KROMAREC_QOS_ADDR, expected a probe IP:port".into());
    }
    let gate = photon_gate::validate(&env, &photon)?;
    let gate_addr = gate
        .as_ref()
        .map(|(addr, _)| std::net::SocketAddr::V4(*addr));
    if gate_addr.is_some_and(|addr| {
        addr == bind || (bind.ip().is_unspecified() && bind.port() == addr.port())
    }) {
        return Err("HTTP and Photon gate address conflict".into());
    }
    if !(1..=4096).contains(&cap) {
        return Err("KROMAREC_MAX_CONNECTIONS must be between 1 and 4096".into());
    }
    let mut config: serde_json::Value =
        serde_json::from_str(include_str!("../compat/api-config-v2.json"))?;
    let www = discovery["WWW"].as_str().ok_or("missing WWW origin")?;
    config["PhotonConfig"]["CloudRegion"] = json!(photon.region);
    config["ShareBaseUrl"] = json!(format!("{www}/{{0}}"));
    let ns = overrides.get("ns").map_or("ns", String::as_str).to_ascii_lowercase();
    if matches!(options.cmd.as_str(), "doctor" | "status") {
        return admin::diagnose(
            options.cmd == "doctor",
            bind,
            &format!("{ns}.{domain}"),
            &path,
            gate_addr,
            network,
        );
    }
    let assets = std::fs::canonicalize(get("KROMAREC_ASSETS", "assets"))
        .map_err(|_| "KROMAREC_ASSETS directory unavailable")?;
    if !assets.is_dir() {
        return Err("KROMAREC_ASSETS must be a directory".into());
    }
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
        && !parent.is_dir()
    {
        return Err("KROMAREC_DB parent directory unavailable".into());
    }
    let trace_startup = get("KROMAREC_TRACE_STARTUP", "false") == "true";
    if options.cmd == "check-config" || trace_startup {
        eprintln!(
            "discovery {scheme}://{ns}.{domain}{suffix}/ profile={profile} entries={} API={}",
            discovery.len(), discovery["API"].as_str().ok_or("missing API origin")?
        );
    }
    if options.cmd == "check-config" {
        println!(
            "configuration OK ({}) HTTP {bind}, {scheme} port {port}, Photon gate {}",
            options
                .file
                .as_deref()
                .map_or_else(|| "environment".into(), |v| v.display().to_string()),
            gate_addr.map_or_else(|| "disabled".into(), |a| a.to_string())
        );
        return Ok(());
    }
    let tcp = TcpListener::bind(bind).await?;
    let settings = Some(Arc::new(settings::Store::open(
        path.to_str().ok_or("invalid DB path")?,
        secret.as_bytes().to_vec(),
    )?));
    let app = Arc::new(App {
        network,
        photon,
        hub: Arc::new(notify::Hub::default()),
        domain,
        config: serde_json::to_vec(&config)?.into(),
        aliases,
        discovery: serde_json::to_vec(&discovery)?.into(),
        assets,
        settings,
        trace_startup,
        signup: get("KROMAREC_PASSWORD_SIGNUP", "false") == "true",
    });
    let _photon_gate = photon_gate::start(&app, gate)?;
    drop(env);
    let routes = axum::Router::new().fallback(dispatch).with_state(app);
    eprintln!(
        "KromaRec listening on {} version={} database=ready",
        tcp.local_addr()?,
        env!("CARGO_PKG_VERSION")
    );
    let (trigger, shutdown) = tokio::sync::oneshot::channel();
    let server = axum::serve(
        BoundedListener {
            tcp,
            client: network.client,
            permits: Arc::new(tokio::sync::Semaphore::new(cap)),
        },
        routes,
    )
    .with_graceful_shutdown(async {
        let _ = shutdown.await;
    });
    let mut server = std::pin::pin!(std::future::IntoFuture::into_future(server));
    tokio::select! {
        result = &mut server => result?,
        _ = stop() => {
            let _ = trigger.send(());
            if let Ok(result) = tokio::time::timeout(Duration::from_secs(10), server).await {
                result?;
            }
        }
    }
    Ok(())
}
