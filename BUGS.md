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
- **Units of a known thing used up before they were recorded cannot be added in one step.** A
  20-pack of button cells: 17 are recorded, the person says 3 were used before the tour, and
  the purchase account reads "3 unaccounted". `ev add --of <ref> --gone used --qty 3` is
  refused by the argument parser (`--gone` conflicts with `--of`, `cli/src/main.rs`). The
  workaround is `ev add --of <ref> --qty 3 --in <place>` then `ev gone <ref> --as used --qty 3`:
  three units that are not there stand in the place for a moment, and one fact writes two
  history events. Expected: `--of` with `--gone` adds a gone portion of the same thing, one
  event, no place needed.
- **`ev buy pack` leaves an existing link at its old quantity.** A line linked to a thing with
  qty 1, then `ev buy pack <line> 20`: the link stays at 1 unit and the account says "bought 1,
  16 too many" until `ev buy link <line> <ref> --qty 20` is run again. Expected: the answer
  says which links now hold fewer units than their thing stands for and gives the `ev buy link
  … --qty` command for each (or offers to raise them), instead of leaving the mismatch to be
  found later.
- **A set split into units with `ev buy pack` has no place for a part that is not a unit.** A
  line for a charger with 8 cells (4 AA + 4 AAA) was given `ev buy pack <line> 8`, and the cells
  were linked with `--qty` (3 AAA, 4 AA). `ev buy link <line> <charger>` then took 1 of the 8
  units: the line reads 8 of 8 linked, as if the charger were a cell, and the AAA not recorded
  yet drops out of the account. The skill puts a set bought as one line on a kit (`ev kit
  purchase`, whose parts already carry counts: `--part "AA=4"`), but nothing says what becomes
  of a line already split with `buy pack` and its unit links, and the two are not meant to be
  combined. Expected: one way to record it. Either a link that is an extra part of the line and
  takes no unit (e.g. `ev buy link <line> <ref> --part`), or a documented move from pack links
  to a kit, with its parts' counts, that keeps every record linked.

- **A root the inventory never inflects is still cut to a shorter written word.** `kapı` →
  `kap`, `veri` → `ver`, `mini` → `min`, `yani` → `yan`, `boya` → `boy`, `powerline` →
  `power`: the word reads as that word plus a valid ending (`kap`+`ı`), and no other written
  form of it shows it is a root. The cases the inventory does show (`altın`, `ünite`, `pense`,
  `cıvata`) and those an ending cannot follow (`varta`, `sabun`, `güneş`, `türkiye`) were fixed
  in v0.18.0. Expected: a root stays whole. The rest needs a dictionary and waits for
  Çözgü's embeddable core. Measure with `tools/measure/stems.py` (1,736/1,919 after the fix).
