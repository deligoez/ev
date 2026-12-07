# Bugs and rough edges

Collected while using `ev`; fixed in batches, not one release per bug. An entry names what
happened, where, and what was expected. Fixed entries move to the release notes of the version
that fixes them.

## Open

- **A purchase line's `image` attachment keeps the absolute path it was imported with, so the
  database does not move between machines.** `ev buy import` stores `file` as given (the
  adapter writes `~/.ev/purchases/<shop>/raw/images/….jpg` expanded to a full path), and
  `ev show <ref> --json` → `purchases[].attachments[].file` returns that path verbatim. After
  the data directory moved to a machine with another home directory, every one of one
  household's ~2,700 `image` attachments names a path that no longer exists, while the same
  files sit under the new data directory. Reading the code (not yet run): `ev buy bring … --type
  image` reads the file at the stored path (`attachments.rs`, `bring_into` → `store_doc`), so a
  line not brought yet fails or aborts the whole bring; taking one back (`take_back`) reads it to
  find the document and silently finds none. Expected: a file under the data directory is kept
  relative to it, like photos and documents (`ev_store`), and output as a full path; existing
  absolute paths under a data directory are rewritten on migration.

- **A root the inventory never inflects is still cut to a shorter written word.** `kapı` →
  `kap`, `veri` → `ver`, `mini` → `min`, `yani` → `yan`, `boya` → `boy`, `powerline` →
  `power`: the word reads as that word plus a valid ending (`kap`+`ı`), and no other written
  form of it shows it is a root. The cases the inventory does show (`altın`, `ünite`, `pense`,
  `cıvata`) and those an ending cannot follow (`varta`, `sabun`, `güneş`, `türkiye`) were fixed
  in v0.18.0. Expected: a root stays whole. The rest needs a dictionary and waits for
  Çözgü's embeddable core. Measure with `tools/measure/stems.py` (1,736/1,919 after the fix).
