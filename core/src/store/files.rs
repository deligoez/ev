//! Files in ev's own store (`photos/`, `docs/`) are kept relative to the database's directory,
//! so the data directory can move: another machine, another user name, a copy opened with
//! `--db`. SQL writes such a path through `ev_store(?)` and reads it through `ev_file(column)`;
//! a path outside the store (a photo not adopted yet) and a web address pass through unchanged.

use std::path::Path;

use rusqlite::functions::FunctionFlags;
use rusqlite::{Connection, OptionalExtension};

/// The store's directories, as the start of a stored path: ev's own (`photos/`, `docs/`) and
/// the adapters' (`purchases/`, where a shop's product pictures are saved;
/// spec/purchase-files.md).
const STORES: [&str; 3] = ["photos/", "docs/", "purchases/"];

/// Registers `ev_store` and `ev_file` on a connection to the database in `home`.
pub(super) fn register(conn: &Connection, home: &Path) -> rusqlite::Result<()> {
    let flags = FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC;
    let prefix = format!("{}/", home.to_string_lossy().trim_end_matches('/'));
    let base = prefix.clone();
    conn.create_scalar_function("ev_store", 1, flags, move |ctx| {
        Ok(ctx.get::<Option<String>>(0)?.map(|p| stored(&p, &prefix)))
    })?;
    conn.create_scalar_function("ev_file", 1, flags, move |ctx| {
        Ok(ctx.get::<Option<String>>(0)?.map(|p| file(&p, &base)))
    })
}

/// A path under `home`'s store as it is kept: relative, `photos/…` or `docs/…`.
fn stored(path: &str, home: &str) -> String {
    match path.strip_prefix(home) {
        Some(rel) if STORES.iter().any(|s| rel.starts_with(s)) => rel.to_string(),
        _ => path.to_string(),
    }
}

/// A kept path as a file to open: a store path under `home`, anything else as it is.
fn file(path: &str, home: &str) -> String {
    if STORES.iter().any(|s| path.starts_with(s)) {
        format!("{home}{path}")
    } else {
        path.to_string()
    }
}

/// The tail of an absolute `path` from another machine that names a file in `home`'s store:
/// the longest one starting with a store directory that exists under `home`.
fn found_in(path: &str, home: &Path) -> Option<String> {
    let parts: Vec<&str> = path.split('/').collect();
    (1..parts.len()).find_map(|i| {
        let tail = parts[i..].join("/");
        (STORES.iter().any(|s| tail.starts_with(s)) && home.join(&tail).is_file()).then_some(tail)
    })
}

/// Schema 38 (spec/purchase-files.md): a product picture's `file` stored absolute, under the
/// data directory of whatever machine imported it, is kept relative when the file is found in
/// this one's store; the text written is what `ev buy import` now stores, so a re-import finds
/// the row. Two rows of a line that become one: the one already in that form stays, taking the
/// other's `brought_to` when it has none.
pub(super) fn relative_images(conn: &Connection, home: &Path) -> crate::Result<()> {
    let tx = conn.unchecked_transaction()?;
    let rows: Vec<(i64, i64, String, Option<i64>)> = {
        let mut stmt = tx.prepare(
            "SELECT id, purchase_id, data, brought_to FROM purchase_attachments
              WHERE kind = 'image' ORDER BY id",
        )?;
        stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
            .collect::<rusqlite::Result<_>>()?
    };
    for (id, purchase, data, brought) in rows {
        let Ok(mut v) = serde_json::from_str::<serde_json::Value>(&data) else {
            continue;
        };
        let Some(file) = v["file"].as_str().filter(|f| f.starts_with('/')) else {
            continue;
        };
        let Some(rel) = found_in(file, home) else {
            continue;
        };
        v["file"] = serde_json::Value::String(rel);
        let new = v.to_string();
        let twin: Option<(i64, Option<i64>)> = tx
            .query_row(
                "SELECT id, brought_to FROM purchase_attachments
                  WHERE purchase_id = ?1 AND kind = 'image' AND data = ?2",
                rusqlite::params![purchase, new],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        match twin {
            Some((twin, twin_brought)) => {
                if twin_brought.is_none() && brought.is_some() {
                    tx.execute(
                        "UPDATE purchase_attachments SET brought_to = ?1 WHERE id = ?2",
                        rusqlite::params![brought, twin],
                    )?;
                }
                tx.execute("DELETE FROM purchase_attachments WHERE id = ?1", [id])?;
            }
            None => {
                tx.execute(
                    "UPDATE purchase_attachments SET data = ?1 WHERE id = ?2",
                    rusqlite::params![new, id],
                )?;
            }
        }
    }
    tx.execute_batch("PRAGMA user_version = 38")?;
    tx.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_store_path_is_kept_relative_and_read_back_under_home() {
        let home = "/data/ev/";
        assert_eq!(super::stored("/data/ev/photos/a.jpg", home), "photos/a.jpg");
        assert_eq!(super::stored("/data/ev/docs/b.pdf", home), "docs/b.pdf");
        assert_eq!(super::file("photos/a.jpg", home), "/data/ev/photos/a.jpg");
        // Outside the store, a web address, another home: unchanged both ways.
        for p in [
            "/tmp/x.jpg",
            "/data/ev/x.jpg",
            "https://example.com/a",
            "/old/photos/a.jpg",
        ] {
            assert_eq!(super::stored(p, home), p);
            assert_eq!(super::file(p, home), p);
        }
    }
}
