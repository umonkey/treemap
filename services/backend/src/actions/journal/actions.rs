use super::schemas::{JournalEntryRead, JournalList, JournalQuery};
use crate::domain::journal::{Cursor, EntityKind, JournalService};
use crate::services::app::{JournalRead, RequirePermission};
use crate::services::Injected;
use crate::types::{Error, Result};
use actix_web::get;
use actix_web::web::{Json, Query};

const DEFAULT_LIMIT: u64 = 100;
const MAX_LIMIT: u64 = 500;

#[get("")]
pub async fn get_journal_action(
    _user: RequirePermission<JournalRead>,
    query: Query<JournalQuery>,
    service: Injected<JournalService>,
) -> Result<Json<JournalList>> {
    let kind = match query.kind.as_deref() {
        Some(name) => EntityKind::from_name(name).ok_or_else(|| {
            Error::BadRequestMessage(format!("Unknown journal entity kind: {name}"))
        })?,
        None => EntityKind::Tree,
    };

    let limit = query.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);

    let entries = service.feed(query.cursor.as_deref(), kind, limit).await?;

    let next_cursor = entries
        .last()
        .map(|entry| Cursor::from_entry(entry).render())
        .or_else(|| query.cursor.clone());

    let entries = entries.iter().map(JournalEntryRead::from_entry).collect();

    Ok(Json(JournalList {
        entries,
        next_cursor,
    }))
}
