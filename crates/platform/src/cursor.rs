//! Cursor sessions on this computer. Titles and flags only; nothing is written, and messages are not read.
use crate::sqlite::Db;
use serde_json::Value;
use smooth_core::agents::CursorRow;
use std::collections::HashSet;
use std::ffi::CStr;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

fn home() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE").map(PathBuf::from)
}
fn molten() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("APPDATA")?).join(r"Cursor\molten"))
}
fn sessions() -> Option<PathBuf> {
    Some(home()?.join(r".grok\agent-host-daemon\sessions"))
}
fn ide_db() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("APPDATA")?).join(r"Cursor\User\globalStorage\state.vscdb"))
}

/// Cursor has left its files here.
pub fn present() -> bool {
    molten().is_some_and(|p| p.is_dir()) || sessions().is_some_and(|p| p.is_dir()) || ide_db().is_some_and(|p| p.is_file())
}

fn mark(path: &Path) -> Option<(u64, SystemTime)> {
    let m = File::open(path).ok()?.metadata().ok()?;
    Some((m.len(), m.modified().ok()?))
}
fn later(a: Option<(u64, SystemTime)>, b: Option<(u64, SystemTime)>) -> Option<(u64, SystemTime)> {
    match (a, b) {
        (None, x) | (x, None) => x,
        (Some(x), Some(y)) => Some((x.0.wrapping_add(y.0), x.1.max(y.1))),
    }
}

/// Changes when Cursor writes session lists or the old composer table.
pub fn stamp() -> Option<(u64, SystemTime)> {
    let mut s = None;
    if let Some(dir) = molten() {
        for name in ["interrupted-turns.json", "sidebar-state.json", "read-cursors.json", "subagent-links.json", "molten-search-index.sqlite", "molten-search-index.sqlite-wal"] {
            s = later(s, mark(&dir.join(name)));
        }
    }
    if let Some(db) = ide_db() {
        s = later(s, mark(&db.with_extension("vscdb-wal")).or_else(|| mark(&db)));
    }
    s.or_else(|| present().then_some((0, UNIX_EPOCH)))
}

fn json(path: &Path) -> Option<Value> {
    serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()
}
fn ids(v: &Value) -> HashSet<String> {
    v.as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default()
}
fn text(v: &Value, k: &str) -> String {
    v[k].as_str().unwrap_or("").to_string()
}
fn flag(v: &Value, k: &str) -> bool {
    v[k].as_bool() == Some(true) || v[k].as_i64() == Some(1) || v[k].as_str() == Some("1")
}
fn ms(v: &Value, k: &str) -> i64 {
    v[k].as_i64().or_else(|| v[k].as_u64().map(|n| n as i64)).or_else(|| v[k].as_str()?.parse().ok()).unwrap_or(0)
}
fn project_of(path: &str) -> String {
    Path::new(path.trim_end_matches(['/', '\\'])).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}
fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}

fn listing(db: &Path) -> Option<Value> {
    let rows = Db::open(db)?.rows(c"SELECT value FROM ItemTable WHERE key = 'agentHost:listingProjection'", 0)?;
    serde_json::from_str(rows.first()?.first()?).ok()
}

fn live_sessions() -> Vec<CursorRow> {
    let Some(dir) = sessions().filter(|p| p.is_dir()) else { return vec![] };
    let molten = molten();
    let running = molten.as_ref().and_then(|d| json(&d.join("interrupted-turns.json"))).map(|v| {
        v.as_object()
            .into_iter()
            .flatten()
            .filter(|(_, t)| t.get("turnId").is_some() && t.get("turnStoppedAtMs").is_none())
            .map(|(id, _)| id.clone())
            .collect::<HashSet<_>>()
    });
    let helpers = molten.as_ref().and_then(|d| json(&d.join("subagent-links.json"))).map(|v| ids(&v)).unwrap_or_default();
    let cutoff = now_ms() - 2 * 24 * 3600 * 1000;
    let mut out = vec![];
    let Ok(entries) = std::fs::read_dir(&dir) else { return out };
    for entry in entries.flatten() {
        let id = entry.file_name().to_string_lossy().into_owned();
        if helpers.contains(&id) {
            continue;
        }
        let Some(meta) = json(&entry.path().join("meta.json")) else { continue };
        if flag(&meta, "isArchived") {
            continue;
        }
        let running = running.as_ref().is_some_and(|s| s.contains(&id));
        if !running && ms(&meta, "updatedAtMs") < cutoff {
            continue;
        }
        let listed = listing(&entry.path().join("session.sqlite"));
        let title = listed.as_ref().map(|v| text(v, "title")).filter(|t| !t.is_empty()).unwrap_or_else(|| text(&meta, "title"));
        if title.trim().is_empty() {
            continue;
        }
        let updated = listed.as_ref().map(|v| ms(v, "updatedAtMs")).filter(|n| *n > 0).unwrap_or_else(|| ms(&meta, "updatedAtMs"));
        let unread = listed.as_ref().is_some_and(|v| flag(v, "isUnread"));
        if !running && !unread && updated < cutoff {
            continue;
        }
        let project = meta["workspacePaths"].as_array().and_then(|a| a.first()).and_then(Value::as_str).map(project_of).unwrap_or_default();
        out.push(CursorRow { id, title, project, run: updated.to_string(), running, unread, blocking: false, plan: false });
    }
    out
}

const COMPOSERS: &CStr = c"
SELECT composerId,
  json_extract(value, '$.name'),
  lastUpdatedAt,
  json_extract(value, '$.hasUnreadMessages'),
  json_extract(value, '$.hasBlockingPendingActions'),
  json_extract(value, '$.hasPendingPlan'),
  json_extract(value, '$.unfinishedRunAt'),
  json_extract(value, '$.unifiedMode'),
  json_extract(value, '$.workspaceIdentifier.uri')
FROM composerHeaders
WHERE isArchived = 0 AND isSubagent = 0
  AND lastUpdatedAt > ?1";

fn ide_sessions() -> Vec<CursorRow> {
    let Some(db) = ide_db().filter(|p| p.is_file()) else { return vec![] };
    let Some(rows) = Db::open(&db).and_then(|d| d.rows(COMPOSERS, now_ms() - 2 * 24 * 3600 * 1000)) else { return vec![] };
    rows.into_iter()
        .filter_map(|v| {
            let [id, title, updated, unread, blocking, plan, unfinished, mode, uri] = <[String; 9]>::try_from(v).ok()?;
            if title.trim().is_empty() || matches!(mode.as_str(), "chat") {
                return None;
            }
            let project = uri.rsplit(['/', '\\']).next().unwrap_or("").to_string();
            Some(CursorRow {
                id,
                title,
                project,
                run: updated,
                running: !unfinished.is_empty() && unfinished != "0",
                unread: unread == "1",
                blocking: blocking == "1",
                plan: plan == "1",
            })
        })
        .collect()
}

/// `None` when Cursor is not on this computer.
pub fn read() -> Option<Vec<CursorRow>> {
    if !present() {
        return None;
    }
    let mut rows = live_sessions();
    let mut seen: HashSet<_> = rows.iter().map(|r| r.id.clone()).collect();
    for row in ide_sessions() {
        if seen.insert(row.id.clone()) {
            rows.push(row);
        }
    }
    Some(rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cursor_records_can_be_read() {
        if !present() {
            return;
        }
        let rows = read().expect("Cursor is here");
        assert!(rows.iter().all(|r| !r.id.is_empty() && !r.title.trim().is_empty()));
    }
}
