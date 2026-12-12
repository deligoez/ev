# Bugs and rough edges

Collected while using `ev`; fixed in batches, not one release per bug. An entry names what
happened, where, and what was expected. Fixed entries move to the release notes of the version
that fixes them.

## Open


- **The `f` numbers of an open series shift when a picture drops out of it.** Nine pictures
  sent with `focus --file` came back as `f69`..`f77`; a few minutes later, with the series never
  closed, `focus --list` showed the same nine as `f68`..`f76` and the next cut took `f77` again.
  One earlier picture had left the list, apparently with no command asking for it. Numbers
  already quoted to the person then point at the neighbouring picture. Expected: an `f` number
  is kept until the series is closed, as frame numbers are (a missing picture leaves a gap).
  Found 2026-12-12 in 0.34.2.
- **`buy link` gives a single-unit record every open unit of the line.** A line of 2 alike cables,
  each recorded on its own: linking the first record (count 1) without `--qty` took both units
  (`→ #… ×2`), and the second was refused with "nothing left to link". Expected: a link takes at
  most the record's own count unless `--qty` says otherwise. Found 2026-12-12 in 0.34.2.
- **`kit link` cannot say how many of a record's units belong to the kit.** A record of 29 alike
  parts, 19 of them from the kit and 10 bought apart, links whole: the part shows `29/20` with a
  check mark, and the one that is really missing is hidden. Splitting it is no way out, since
  alike portions in one place join. Expected: `ev kit link <kit> <n> <record> --qty 19`, as
  `buy link --qty` does. Found 2026-12-12 in 0.34.2.
- **The ui panics while rendering placement after portion moves into nested containers.**
  `thread 'main' panicked at core/src/placement.rs:485:43: no entry found for key` — the ui
  process died (run with `RUST_BACKTRACE=1` for a backtrace). Happened right after several
  moves were recorded in one session: single-cable records were placed into a container that
  is itself a child of another container, alongside moves into Samla boxes; on the next ui
  render the placement code looked up a HashMap key that did not exist. Expected: the ui
  renders placement defensively (missing key = skip the tile, log a warning), never panics
  the process. Found 2026-12-12.
- **`done` on a record with several planned moves leaves the other portions' moves pending.**
  One `move --qty` per destination was planned from the same record, and one `done` closed only
  the move of the addressed portion; the second portion was split off with its planned move
  still pending ("bekleyen taşıma"), discovered only by reading `show`. Expected: confirming
  the placements closes every planned move of the record that was confirmed together (the
  person said "koydum" once for all of them), or `done` lists what is still pending so the
  remainder is visible. Found 2026-12-12 with a qty-split into two holders.
- **A parent whose every child place is reviewed still shows unreviewed in the ui.** Reviews
  are recorded per place, and a furniture/compartment node that only holds drawers has no
  review of its own, so the ui colors the drawers green but keeps the parent gray even when
  nothing is left inside it. Expected: a parent rolls its children's tour status up (green
  when every child place is toured, and the rollup cleared again when a child changes), or
  the ui otherwise marks fully toured parents. Found 2026-12-11 while touring a Kallax
  compartment whose both drawers are toured.
- **Several tags given in one string are stored as one malformed tag.** `ev edit --stdin` with
  `"tags": "+a,+b"` is accepted and stores the single tag `a,+b`; `"a,b"` without the plus is
  refused with a clear message. Expected: split on the comma, or refuse a comma or a plus
  inside a tag and point to the array form (`["+a", "+b"]`). `ev audit` could list tags that
  already hold one. Found 2026-12-12 in 0.34.2.
- **A root the inventory never inflects is still cut to a shorter written word.** `kapı` →
  `kap`, `veri` → `ver`, `mini` → `min`, `yani` → `yan`, `boya` → `boy`, `powerline` →
  `power`: the word reads as that word plus a valid ending (`kap`+`ı`), and no other written
  form of it shows it is a root. The cases the inventory does show (`altın`, `ünite`, `pense`,
  `cıvata`) and those an ending cannot follow (`varta`, `sabun`, `güneş`, `türkiye`) were fixed
  in v0.18.0. Expected: a root stays whole. The rest needs a dictionary and waits for
  Çözgü's embeddable core. Measure with `tools/measure/stems.py` (1,736/1,919 after the fix).
