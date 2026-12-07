# Purchase files kept relative to the data directory

## Decision

A file a purchase line points to under the data directory, the product pictures an adapter
saves under `purchases/` (an `image` attachment's `file`), is kept relative to the directory of
the database, like photos and documents (schema 29), and given as a full path in every output.

1. **On import:** `ev buy import` stores `file` as `purchases/…` when it is under the data
   directory's `purchases/`; a file elsewhere stays as it was given.
2. **On reading:** `ev show`, `ev buy show` and `ev buy bring` (and taking back with `ev buy
   unlink`) get the full path under the current data directory, wherever the database is.
3. **Schema 38 rewrites what was stored absolute.** The stored path names the machine it was
   imported on, so its prefix is not the current data directory. For each `image` attachment
   whose `file` is absolute, the migration takes the longest tail of the path that exists
   beside the database (`purchases/<shop>/raw/images/x.jpg`, then shorter) and keeps that; a
   path with no such tail stays as it was, and nothing else of the row changes.
4. **The same row stays one row.** An attachment is matched by its stored text, so import
   normalises `file` before it looks for the row, and the migration writes the very text import
   would write now: re-importing a migrated line adds nothing and keeps `brought_to`. Two rows
   of one line that become the same text (the same picture imported on both machines) are one:
   the row already in that form stays, takes the other's `brought_to` when it has none, and the
   other goes.

## Why

The data directory moved to a machine with another home directory. Photos and documents had
been relative since schema 29 and moved with it; the ~2,700 product pictures of one household's
purchase lines kept the old machine's absolute paths, so bringing a picture to its thing read a
file that no longer existed, and taking one back silently found nothing.

## Model

`purchases/` joins `photos/` and `docs/` as a store directory for `ev_store` / `ev_file`
(store/files.rs). Schema 38 is a Rust step (as schema 32 is): it needs the file system.

## Not now

- Other absolute paths a line may carry in its raw data: only `file` is read back by ev.
