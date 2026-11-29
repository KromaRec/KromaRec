//! Worn legacy avatars and wardrobe slots have different upstream contracts.
use crate::{json_body, settings::Store};
use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
    response::{IntoResponse, Response},
};
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::{Value, json};
use std::time::Duration;

pub const DEFAULT: &str = include_str!("../compat/avatar/default-avatar.json");
const BODY_LIMIT: usize = 64 * 1024;
const MAX_SLOTS: i64 = 32;

#[derive(Clone, Copy)]
pub enum Action {
    Own,
    Set,
    Saved,
    CurrentOutfit,
    SaveSlot { echo: bool },
}

pub async fn public(store: Option<&Store>, id: &str) -> Response {
    let Ok(id) = id.parse::<i64>() else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    let Some(store) = store else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };
    match store.with_db(move |db| avatar(db, id)).await {
        Ok(raw) => match serde_json::from_str::<Value>(&raw) {
            Ok(Value::Object(mut fields)) => {
                fields.retain(|k, _| {
                    matches!(
                        k.as_str(),
                        "OutfitSelections" | "FaceFeatures" | "SkinColor" | "HairColor"
                    )
                });
                json_body(StatusCode::OK, Value::Object(fields).to_string())
            }
            _ => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        },
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

fn avatar(db: &Connection, player: i64) -> rusqlite::Result<String> {
    let stored: Option<Option<String>> = db
        .prepare_cached("SELECT avatar_json FROM local_account WHERE id=?")?
        .query_row([player], |r| r.get(0))
        .optional()?;
    Ok(stored.flatten().unwrap_or_else(|| DEFAULT.to_owned()))
}

pub async fn serve(store: Option<&Store>, request: Request<Body>, action: Action) -> Response {
    let Some(store) = store else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };
    let Some(identity) = store.access_identity(request.headers()) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let player = identity.id;
    let write = matches!(action, Action::Set | Action::SaveSlot { .. });
    let mut payload = String::new();
    let mut slot = 0;
    if write {
        // Recheck the generation inside the database job after reading the body.
        if store.authenticate(request.headers()).await.is_none() {
            return StatusCode::UNAUTHORIZED.into_response();
        }
        let bytes = match tokio::time::timeout(
            Duration::from_secs(10),
            to_bytes(request.into_body(), BODY_LIMIT),
        )
        .await
        {
            Err(_) => return StatusCode::REQUEST_TIMEOUT.into_response(),
            Ok(Err(_)) => return StatusCode::PAYLOAD_TOO_LARGE.into_response(),
            Ok(Ok(bytes)) => bytes,
        };
        let Ok(Value::Object(fields)) = serde_json::from_slice(&bytes) else {
            return StatusCode::BAD_REQUEST.into_response();
        };
        if matches!(action, Action::SaveSlot { .. }) {
            let Some(number) = fields.get("Slot").and_then(Value::as_i64) else {
                return StatusCode::BAD_REQUEST.into_response();
            };
            slot = number;
        }
        payload = Value::Object(fields).to_string();
    }
    store.with_db(move |db| {
        if !identity.is_current(db)? {
            return Ok(StatusCode::UNAUTHORIZED.into_response());
        }
        let data = match action {
            Action::Own => avatar(db, player)?,
            Action::Set => {
                if db.execute("UPDATE local_account SET avatar_json=?1 WHERE id=?2", params![payload,player])? == 0 {
                    return Ok(StatusCode::NOT_FOUND.into_response());
                }
                payload
            }
            Action::SaveSlot { echo } => {
                if !db.query_row("SELECT EXISTS(SELECT 1 FROM local_account WHERE id=?)",[player],|row| row.get::<_,bool>(0))? {
                    return Ok(StatusCode::NOT_FOUND.into_response());
                }
                // Replacements always work at capacity. One SQL statement enforces the quota.
                let changed = db.execute("INSERT INTO saved_outfit(player,slot,payload)
                    SELECT ?1,?2,?3 WHERE EXISTS(SELECT 1 FROM saved_outfit WHERE player=?1 AND slot=?2)
                    OR (SELECT count(*) FROM saved_outfit WHERE player=?1) < ?4
                    ON CONFLICT(player,slot) DO UPDATE SET payload=excluded.payload",
                    params![player,slot,payload,MAX_SLOTS])?;
                if changed == 0 {return Ok(StatusCode::CONFLICT.into_response());}
                if echo {payload} else {json!({"Success":true,"Slot":slot}).to_string()}
            }
            Action::Saved => db.query_row("SELECT json_group_array(json(payload) ORDER BY slot) FROM saved_outfit WHERE player=?", [player], |r| r.get(0))?,
            Action::CurrentOutfit => db.query_row("SELECT payload FROM saved_outfit WHERE player=? AND slot=0", [player], |r|r.get(0)).optional()?.unwrap_or_else(|| json!({"FaceFeatures":"","HairColor":"","OutfitSelections":"","SkinColor":""}).to_string()),
        };
        Ok(json_body(StatusCode::OK, data))
    }).await.unwrap_or_else(|_|StatusCode::INTERNAL_SERVER_ERROR.into_response())
}
