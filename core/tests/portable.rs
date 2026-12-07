//! The data directory can move: files in the store are kept relative to the database, so a
//! copy elsewhere (another machine, a copy opened with --db) shows its own photos and documents.

use std::path::Path;

use ev_core::{Inventory, NewNode};

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let target = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_dir(&e.path(), &target);
        } else {
            std::fs::copy(e.path(), target).unwrap();
        }
    }
}

#[test]
fn a_moved_data_directory_shows_its_own_photos_and_documents() {
    let dir = tempfile::tempdir().unwrap();
    let first = dir.path().join("first");
    let photo = dir.path().join("drawer.png");
    image::RgbImage::from_pixel(20, 10, image::Rgb([9, 9, 9]))
        .save(&photo)
        .unwrap();
    let invoice = dir.path().join("invoice.pdf");
    std::fs::write(&invoice, b"%PDF-1.4\n%%EOF\n").unwrap();
    {
        let mut inv = Inventory::open(&first.join("ev.db")).unwrap();
        inv.add(NewNode {
            name: "Ev".into(),
            kind: "home".into(),
            ..Default::default()
        })
        .unwrap();
        inv.photo_add("Ev", &photo, None, None).unwrap();
        inv.doc_add(
            &invoice,
            &ev_core::NewDoc {
                kind: "invoice".into(),
                ..Default::default()
            },
            &["Ev".to_string()],
        )
        .unwrap();
    }
    let second = dir.path().join("second");
    copy_dir(&first, &second);
    std::fs::remove_dir_all(&first).unwrap();

    let inv = Inventory::open(&second.join("ev.db")).unwrap();
    let photos = inv.photo_list("Ev").unwrap()["photos"].clone();
    let path = photos[0]["path"].as_str().unwrap();
    assert!(path.starts_with(second.to_str().unwrap()), "{path}");
    assert_eq!(photos[0]["exists"], true);
    let shown = inv.show("Ev", false).unwrap();
    let file = shown["documents"][0]["file"].as_str().unwrap();
    assert!(file.starts_with(second.to_str().unwrap()), "{file}");
    assert!(Path::new(file).exists());
}

#[test]
fn schema_29_keeps_the_store_paths_of_an_older_inventory_relative() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("ev.db");
    Inventory::open(&db)
        .unwrap()
        .add(NewNode {
            name: "Ev".into(),
            kind: "home".into(),
            ..Default::default()
        })
        .unwrap();
    // As schema 28 left it: absolute paths, one in the store and one outside it.
    let inside = dir.path().join("photos").join("a.jpg");
    {
        let c = rusqlite::Connection::open(&db).unwrap();
        c.execute(
            "INSERT INTO photos (node_id, position, path) VALUES (1, 0, ?1), (1, 1, '/elsewhere/b.jpg')",
            [inside.to_str().unwrap()],
        )
        .unwrap();
        // Back to 28: what schemas 30 to 36 added goes too, or reopening adds it twice.
        c.execute_batch(
            "DROP INDEX nodes_thing; ALTER TABLE nodes DROP COLUMN thing;
             ALTER TABLE kits DROP COLUMN purchase_id; ALTER TABLE nodes DROP COLUMN waits_for;
             ALTER TABLE nodes DROP COLUMN came_at; DROP TABLE departures;
             ALTER TABLE coverages DROP COLUMN purchase_id; DROP TABLE upkeep;
             ALTER TABLE purchases DROP COLUMN period; ALTER TABLE purchases DROP COLUMN about_id;
             PRAGMA user_version = 28;",
        )
        .unwrap();
    }
    drop(Inventory::open(&db).unwrap());
    let c = rusqlite::Connection::open(&db).unwrap();
    let kept: Vec<String> = c
        .prepare("SELECT path FROM photos ORDER BY position")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(kept, ["photos/a.jpg", "/elsewhere/b.jpg"]);
    let version: i64 = c
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .unwrap();
    assert_eq!(version, ev_core::SCHEMA_VERSION);
}

#[test]
fn a_migration_reaches_the_file_while_another_reader_is_open() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("ev.db");
    drop(Inventory::open(&db).unwrap());
    rusqlite::Connection::open(&db)
        .unwrap()
        .execute_batch(
            "ALTER TABLE nodes DROP COLUMN came_at; DROP TABLE departures;
             ALTER TABLE coverages DROP COLUMN purchase_id; DROP TABLE upkeep;
             ALTER TABLE purchases DROP COLUMN period; ALTER TABLE purchases DROP COLUMN about_id;
             PRAGMA user_version = 33;",
        )
        .unwrap();
    // An open `ev ui` keeps SQLite from folding the log in when the migrating command closes.
    let ui = rusqlite::Connection::open(&db).unwrap();
    ui.query_row("SELECT count(*) FROM nodes", [], |r| r.get::<_, i64>(0))
        .unwrap();
    drop(Inventory::open(&db).unwrap());
    // The file alone, as git commits it, is on the new schema.
    let file = rusqlite::Connection::open_with_flags(
        format!("file:{}?immutable=1", db.display()),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY | rusqlite::OpenFlags::SQLITE_OPEN_URI,
    )
    .unwrap();
    let version: i64 = file
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .unwrap();
    assert_eq!(version, ev_core::SCHEMA_VERSION);
    drop(ui);
}

/// A home with a TV and a shop's line for it, imported with the product pictures `files`.
fn shop_line(inv: &mut Inventory, files: &[&str]) {
    for (name, kind, parent) in [("Ev", "home", None), ("Televizyon", "item", Some("Ev"))] {
        inv.add(NewNode {
            name: name.into(),
            kind: kind.into(),
            parent: parent.map(Into::into),
            ..Default::default()
        })
        .unwrap();
    }
    let mut lines = String::from(
        r#"{"type":"purchase","source":"shop","key":"o1","name":"OLED TV","ordered_at":"2022-02-08"}"#,
    );
    for f in files {
        lines.push('\n');
        lines.push_str(
            &serde_json::json!({"type": "image", "source": "shop", "purchase": "o1", "file": f})
                .to_string(),
        );
    }
    inv.buy_import(&lines).unwrap();
}

fn picture(path: &Path) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    image::RgbImage::from_pixel(8, 8, image::Rgb([1, 2, 3]))
        .save(path)
        .unwrap();
}

#[test]
fn a_moved_data_directory_brings_and_takes_back_its_product_pictures() {
    let dir = tempfile::tempdir().unwrap();
    let first = dir.path().join("first");
    let file = first.join("purchases/shop/raw/images/tv.jpg");
    picture(&file);
    {
        let mut inv = Inventory::open(&first.join("ev.db")).unwrap();
        shop_line(&mut inv, &[file.to_str().unwrap()]);
        inv.buy_link(1, "Televizyon", None).unwrap();
    }
    let second = dir.path().join("second");
    copy_dir(&first, &second);
    std::fs::remove_dir_all(&first).unwrap();

    let mut inv = Inventory::open(&second.join("ev.db")).unwrap();
    let shown = inv.buy_show(1).unwrap();
    let file = shown["purchase"]["attachments"][0]["file"]
        .as_str()
        .unwrap();
    assert_eq!(
        Path::new(file),
        second.join("purchases/shop/raw/images/tv.jpg")
    );
    let v = inv.buy_bring(1, "Televizyon", &[], &[]).unwrap();
    assert_eq!(v["brought"].as_array().unwrap().len(), 1, "{v}");
    let v = inv.buy_unlink(1, "Televizyon").unwrap();
    assert_eq!(v["taken_back"][0]["type"], "image", "{v}");
}

#[test]
fn schema_38_keeps_product_pictures_found_in_the_store_relative() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("ev.db");
    let here = |name: &str| dir.path().join("purchases/shop/raw/images").join(name);
    picture(&here("a.jpg"));
    picture(&here("b.jpg"));
    // Imported on another machine: absolute under its data directory. `b` was imported here
    // too (kept relative) and brought from there; `gone` has no file in this store.
    let old = "/old/home/.ev/purchases/shop/raw/images";
    {
        let mut inv = Inventory::open(&db).unwrap();
        shop_line(
            &mut inv,
            &[
                &format!("{old}/a.jpg"),
                &format!("{old}/b.jpg"),
                here("b.jpg").to_str().unwrap(),
                &format!("{old}/gone.jpg"),
            ],
        );
    }
    {
        let c = rusqlite::Connection::open(&db).unwrap();
        c.execute_batch(
            "UPDATE purchase_attachments SET brought_to = 2 WHERE data LIKE '%/old/%b.jpg%';
             PRAGMA user_version = 37;",
        )
        .unwrap();
    }
    let mut inv = Inventory::open(&db).unwrap();
    let c = rusqlite::Connection::open(&db).unwrap();
    let rows: Vec<(String, Option<i64>)> = c
        .prepare("SELECT data, brought_to FROM purchase_attachments ORDER BY id")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    let file = |d: &str| serde_json::from_str::<serde_json::Value>(d).unwrap()["file"].clone();
    let kept: Vec<_> = rows.iter().map(|(d, b)| (file(d), *b)).collect();
    assert_eq!(
        kept,
        [
            ("purchases/shop/raw/images/a.jpg".into(), None),
            ("purchases/shop/raw/images/b.jpg".into(), Some(2)),
            (format!("{old}/gone.jpg").into(), None),
        ]
    );
    // The adapter run again here finds every row it wrote before.
    let mut again = String::from(
        r#"{"type":"purchase","source":"shop","key":"o1","name":"OLED TV","ordered_at":"2022-02-08"}"#,
    );
    for f in ["a.jpg", "b.jpg"] {
        again.push('\n');
        again.push_str(
            &serde_json::json!({"type": "image", "source": "shop", "purchase": "o1",
                                "file": here(f).to_str().unwrap()})
            .to_string(),
        );
    }
    let v = inv.buy_import(&again).unwrap();
    assert_eq!(v["imported"]["attachments"], 0, "{v}");
}
