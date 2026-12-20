use crate::{json_body, not_found, notify::Hub, settings::Store};
use axum::{
    body::{Body, HttpBody, to_bytes},
    http::{Method, Request, StatusCode, header},
    response::{IntoResponse, Response},
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::{Value, json};
use std::{sync::Arc, time::Duration};

pub const COLUMNS: &str =
    "id,username,platforms,created_at,identity_flags,personal_pronouns,profile_image,banner_image";

pub fn profile(row: &rusqlite::Row<'_>) -> rusqlite::Result<Value> {
    let mut value = dto(
        row.get(0)?,
        row.get::<_, String>(1)?,
        row.get(2)?,
        row.get::<_, String>(3)?,
    );
    value["identityFlags"] = json!(row.get::<_, i64>(4)?);
    value["personalPronouns"] = json!(row.get::<_, i64>(5)?);
    value["profileImage"] = Value::String(row.get(6)?);
    value["bannerImage"] = Value::String(row.get(7)?);
    Ok(value)
}

fn dto(id: i64, name: String, platforms: i64, created: String) -> Value {
    json!({"accountId":id,"username":name,"displayName":name,"profileImage":"DefaultProfileImage.jpg",
        "bannerImage":"","displayEmoji":"","isJunior":false,"platforms":platforms,
        "personalPronouns":0,"identityFlags":0,"createdAt":created})
}

pub fn random<const N: usize>() -> rusqlite::Result<[u8; N]> {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes).map_err(|_| rusqlite::Error::InvalidQuery)?;
    Ok(bytes)
}

pub fn create(db: &Connection, platforms: i64, hash: Option<String>) -> rusqlite::Result<Value> {
    let name = format!("Player{}", URL_SAFE_NO_PAD.encode(random::<12>()?));
    db.query_row(
        "INSERT INTO local_account(id,username,platforms,created_at,password_hash)
         SELECT COALESCE(MAX(id),1)+1,?1,?2,strftime('%Y-%m-%dT%H:%M:%fZ','now'),?3 FROM local_account
         RETURNING id,username,platforms,created_at,identity_flags,personal_pronouns,profile_image,banner_image",
        params![name, platforms, hash], profile
    )
}

pub(crate) fn is_urlencoded(mime: &str) -> bool {
    mime.split(';')
        .next()
        .unwrap_or("")
        .trim()
        .eq_ignore_ascii_case("application/x-www-form-urlencoded")
}

pub async fn form(
    request: Request<Body>,
) -> Result<std::collections::BTreeMap<String, String>, StatusCode> {
    Ok(form_pairs(request).await?.into_iter().collect())
}

pub(crate) async fn form_pairs(
    request: Request<Body>,
) -> Result<Vec<(String, String)>, StatusCode> {
    let mime = request
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if !is_urlencoded(mime) {
        return Err(StatusCode::UNSUPPORTED_MEDIA_TYPE);
    }
    let bytes = tokio::time::timeout(Duration::from_secs(10), to_bytes(request.into_body(), 8192))
        .await
        .map_err(|_| StatusCode::REQUEST_TIMEOUT)?
        .map_err(|_| StatusCode::PAYLOAD_TOO_LARGE)?;
    Ok(form_urlencoded::parse(&bytes).into_owned().collect())
}

fn public_by_id(db: &Connection, id: i64) -> rusqlite::Result<Value> {
    let mut query =
        db.prepare_cached(&format!("SELECT {COLUMNS} FROM local_account WHERE id=?1"))?;
    if let Some(account) = query.query_row([id], profile).optional()? {
        return Ok(account);
    }
    let created = db.query_row("SELECT strftime('%Y-%m-%dT%H:%M:%fZ','now')", [], |r| {
        r.get(0)
    })?;
    Ok(dto(id, format!("Player{id}"), 0, created))
}

// Shared 8 KiB limit for both form encodings. Presence locks must never
// be treated as absent just because the sender used multipart.
pub(crate) async fn form_or_multipart(
    request: Request<Body>,
    wanted: &str,
) -> Result<Vec<(String, String)>, StatusCode> {
    let mime = request
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if is_urlencoded(mime) {
        return form_pairs(request).await;
    }
    let boundary = multer::parse_boundary(mime).map_err(|_| StatusCode::UNSUPPORTED_MEDIA_TYPE)?;
    let bytes = tokio::time::timeout(Duration::from_secs(10), to_bytes(request.into_body(), 8192))
        .await
        .map_err(|_| StatusCode::REQUEST_TIMEOUT)?
        .map_err(|_| StatusCode::PAYLOAD_TOO_LARGE)?;
    let mut parts = multer::Multipart::new(Body::from(bytes).into_data_stream(), boundary);
    let mut result = Vec::new();
    while let Some(part) = parts
        .next_field()
        .await
        .map_err(|_| StatusCode::BAD_REQUEST)?
    {
        if part.name().is_some_and(|key| key.eq_ignore_ascii_case(wanted)) {
            if part.file_name().is_some() {
                return Err(StatusCode::BAD_REQUEST);
            }
            result.push((
                wanted.to_owned(),
                String::from_utf8(part.bytes().await.map_err(|_| StatusCode::BAD_REQUEST)?.to_vec())
                    .map_err(|_| StatusCode::BAD_REQUEST)?,
            ));
        }
    }
    Ok(result)
}

async fn bulk(store: &Store, request: Request<Body>, method: Method) -> Response {
    let mut fields: Vec<_> = form_urlencoded::parse(request.uri().query().unwrap_or("").as_bytes())
        .into_owned()
        .collect();
    if method == Method::POST && request.body().size_hint().exact() != Some(0) {
        match form_or_multipart(request, "id").await {
            Ok(body) => fields.extend(body),
            Err(status) => return status.into_response(),
        }
    }
    let mut ids = Vec::new();
    for (_, value) in fields.iter().filter(|(key, _)| key == "id") {
        for id in value
            .split(',')
            .filter_map(|s| s.trim().parse::<i64>().ok())
        {
            if !ids.contains(&id) {
                if ids.len() == 100 {
                    return StatusCode::BAD_REQUEST.into_response();
                }
                ids.push(id);
            }
        }
    }
    match store
        .with_db(move |db| {
            ids.into_iter()
                .map(|id| public_by_id(db, id))
                .collect::<rusqlite::Result<Vec<_>>>()
        })
        .await
    {
        Ok(rows) => json_body(StatusCode::OK, json!(rows).to_string()),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

fn private_profile(mut value: Value) -> Value {
    value["email"] = json!("");
    value["birthday"] = json!("1904-01-01T00:00:00.000Z");
    value["availableUsernameChanges"] = json!(3);
    value["isDeleted"] = json!(false);
    value
}

async fn search(store: &Store, uri: &axum::http::Uri) -> Response {
    let mut name = None;
    let mut take = None;
    for (key, value) in form_urlencoded::parse(uri.query().unwrap_or_default().as_bytes()) {
        match key.as_ref() {
            "name" if name.is_none() => {
                name = Some(value.trim().to_owned());
            }
            "take" if take.is_none() => {
                take = value.parse::<i64>().ok();
            }
            _ => {}
        }
    }
    let Some(name) = name.filter(|s| !s.is_empty()) else {
        return json_body(StatusCode::OK, "[]");
    };
    let mut pattern = String::with_capacity(name.len() + 1);
    for c in name.chars() {
        if matches!(c, '%' | '_' | '!') {
            pattern.push('!');
        }
        pattern.push(c);
    }
    pattern.push('%');
    let limit = take.unwrap_or(20).clamp(1, 20);
    match store.with_db(move |db| {
        db.prepare_cached(&format!("SELECT {COLUMNS} FROM local_account WHERE username LIKE ?1 ESCAPE '!' ORDER BY username LIMIT ?2"))?
            .query_map(params![pattern,limit],profile)?.collect::<rusqlite::Result<Vec<_>>>()
    }).await {
        Ok(accounts) => json_body(StatusCode::OK,json!(accounts).to_string()),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response()
    }
}

pub async fn serve(
    store: &Store,
    request: Request<Body>,
    method: Method,
    signup: bool,
    hub: &Arc<Hub>,
) -> Response {
    let path = request.uri().path();
    if method == Method::GET && path == "/account/search" {
        return search(store, request.uri()).await;
    }
    if path == "/account/bulk" && matches!(method, Method::GET | Method::POST) {
        return bulk(store, request, method).await;
    }
    if method == Method::POST && path == "/account/create" {
        if !signup {
            return StatusCode::FORBIDDEN.into_response();
        }
        let fields = match form(request).await {
            Ok(fields) => fields,
            Err(status) => return status.into_response(),
        };
        let platforms = fields
            .get("platform")
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);
        return match store.with_db(move |db| create(db, platforms, None)).await {
            Ok(value) => json_body(
                StatusCode::OK,
                json!({"success":true,"value":value}).to_string(),
            ),
            Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        };
    }
    let edit = match (&method, path) {
        (&Method::PUT, "/account/me/profileimage") => Some(("profile_image", "imageName")),
        (&Method::PUT, "/account/me/bannerimage") => Some(("banner_image", "imageName")),
        (&Method::PUT, "/account/me/bio") => Some(("bio", "bio")),
        (&Method::POST | &Method::PUT, "/account/me/identityflags") => {
            Some(("identity_flags", "identityFlags"))
        }
        (&Method::PUT, "/account/me/personalpronouns") => {
            Some(("personal_pronouns", "pronounFlags"))
        }
        _ => None,
    };
    if let Some((column, field)) = edit {
        let Some(identity) = store.access_identity(request.headers()) else {
            return StatusCode::UNAUTHORIZED.into_response();
        };
        let Ok(mut fields) = form(request).await else {
            return StatusCode::BAD_REQUEST.into_response();
        };
        let Some(value) = fields.remove(field) else {
            return StatusCode::BAD_REQUEST.into_response();
        };
        let value = if field == "imageName" {
            if value.len() > 512
                || value.trim().is_empty()
                || value.contains([':', '?', '#', '\\', '%'])
                || value.chars().any(char::is_control)
                || value.split('/').any(|s| matches!(s, "" | "." | ".."))
            {
                return StatusCode::BAD_REQUEST.into_response();
            }
            rusqlite::types::Value::Text(value)
        } else if column == "bio" {
            if value.encode_utf16().count() > 255 {
                return StatusCode::BAD_REQUEST.into_response();
            }
            rusqlite::types::Value::Text(value)
        } else {
            let Ok(value) = value.trim().parse::<i64>() else {
                return StatusCode::BAD_REQUEST.into_response();
            };
            rusqlite::types::Value::Integer(value)
        };
        let hub = Arc::clone(hub);
        return store
            .with_db(move |db| {
                if !identity.is_current(db)? {
                    return Ok(StatusCode::UNAUTHORIZED.into_response());
                }
                let id = identity.id;
                let account = db
                    .prepare_cached(&format!(
                        "UPDATE local_account SET {column}=?1 WHERE id=?2 RETURNING {COLUMNS}"
                    ))?
                    .query_row(params![value, id], profile)
                    .optional()?;
                let Some(public) = account else {
                    return Ok(StatusCode::NOT_FOUND.into_response());
                };
                hub.send(id, "SelfAccountUpdate", private_profile(public.clone()));
                hub.broadcast_profile(public);
                Ok(json_body(StatusCode::OK, r#"{"success":true}"#))
            })
            .await
            .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response());
    }
    if method == Method::GET
        && let Some(raw) = path
            .strip_prefix("/account/")
            .and_then(|s| s.strip_suffix("/bio"))
    {
        let Ok(id) = raw.parse::<i64>() else {
            return StatusCode::BAD_REQUEST.into_response();
        };
        return match store
            .with_db(move |db| {
                db.prepare_cached("SELECT bio FROM local_account WHERE id=?1")?
                    .query_row([id], |row| row.get::<_, String>(0))
                    .optional()
            })
            .await
        {
            Ok(value) => json_body(
                StatusCode::OK,
                json!({"accountId":id,"bio":value.unwrap_or_default()}).to_string(),
            ),
            Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        };
    }
    if method != Method::GET {
        return not_found();
    }
    let private = path == "/account/me";
    let query = if private {
        let Some(id) = store.authenticate(request.headers()).await else {
            return StatusCode::UNAUTHORIZED.into_response();
        };
        Lookup::Id(id)
    } else if let Some(name) = path.strip_prefix("/account/username/") {
        let Ok(name) = percent_encoding::percent_decode_str(name).decode_utf8() else {
            return StatusCode::BAD_REQUEST.into_response();
        };
        Lookup::Name(name.trim().trim_start_matches('@').to_owned())
    } else if let Some(id) = path
        .strip_prefix("/account/")
        .filter(|id| !id.contains('/') && !matches!(*id, "bulk" | "search"))
    {
        let Ok(id) = id.parse::<i64>() else {
            return StatusCode::BAD_REQUEST.into_response();
        };
        Lookup::Id(id)
    } else {
        return not_found();
    };
    let found = store
        .with_db(move |db| match query {
            Lookup::Id(id) => Ok((StatusCode::OK, public_by_id(db, id)?)),
            Lookup::Name(name) => {
                let mut statement = db.prepare_cached(&format!(
                    "SELECT {COLUMNS} FROM local_account WHERE username=?1"
                ))?;
                Ok(match statement.query_row([&name], profile).optional()? {
                    Some(value) => (StatusCode::OK, value),
                    None => (
                        StatusCode::NOT_FOUND,
                        json!({"error":format!("There's no player called @{name}.")}),
                    ),
                })
            }
        })
        .await;
    match found {
        Ok((status, value)) => {
            let value = if private {
                private_profile(value)
            } else {
                value
            };
            json_body(status, value.to_string())
        }
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

enum Lookup {
    Id(i64),
    Name(String),
}
