# Bugs and rough edges

Collected while using `ev`; fixed in batches, not one release per bug. An entry names what
happened, where, and what was expected. Fixed entries move to the release notes of the version
that fixes them.

## Open


- **`show --text` keeps the "photo out of date" line after a newer photo is attached.** A place
  marked with `photo stale --why …`, then given a new photo with `photo add`: the JSON says
  `photo.current: true` and `todo` leaves the place out, but `show --text` (and the answer of
  `review --as toured`) still prints the old mark with its reason, as if the new photo were the
  stale one. Expected: the line goes when a newer photo lands, or names the photo it was about.
  Found 2026-12-13 in 0.34.2.
- **The `f` numbers of an open series shift when a picture drops out of it.** Nine pictures
  sent with `focus --file` came back as `f69`..`f77`; a few minutes later, with the series never
  closed, `focus --list` showed the same nine as `f68`..`f76` and the next cut took `f77` again.
  One earlier picture had left the list, apparently with no command asking for it. Numbers
  already quoted to the person then point at the neighbouring picture. Expected: an `f` number
  is kept until the series is closed, as frame numbers are (a missing picture leaves a gap).
  Found 2026-12-12 in 0.34.2.
  Seen again 2026-12-13, much larger: a series that had reached `f107` gave a new mark `f81`;
  six pictures sent as `f82`..`f87` were `f58`..`f63` minutes later, after one `photo cut f82`
  that worked, and `photo cut f83` was refused ("has no f83 (64 picture(s))"). When the number
  still exists the command takes the wrong photo with no error.
  Cause (reproduced on a temporary database): ev deletes the copies itself. Every command that
  draws one calls `scratch_path` (`core/src/store/photos.rs`), which removes files older than
  24 hours from `<temp>/ev-marks`, also those an open series shows; `series_of`
  (`core/src/plan.rs`) then leaves out pictures whose file is gone, and `f` is only the position
  in what remains. macOS cleaning the temp folder, or a sent file being moved, does the same.
  So a fix needs both: a picture's number stored with it, and copies of the open series kept
  from the pruning (or kept somewhere durable).
- **`photo cut fN --rotate` adds the turned photo as a new picture instead of replacing `fN`.**
  `photo cut f3 … --rotate 90` on a picture sent with `focus --file` leaves the sideways `f3` in
  the series and adds the upright cut at the end; the same cut without `--rotate` takes `f3`'s
  place. Cause (reproduced): the cut is drawn on the turned copy (`<photo>-turned-<ms>.jpg`), so
  neither its source nor its name matches the picture's in `focus_in` (`core/src/plan.rs`), and
  `turned` is not among `MARKED_KINDS`. Expected: the turned cut takes `fN`'s place, and `fN`
  then names the turned photo. Found 2026-12-13 in 0.34.2.
- **A thing recorded already gone cannot say who received it.** `ev add --of <ref> --gone give
  --qty 1 --to <place>` is refused (`past_no_place_fields`), `ev gone` has no `--to`, and on a
  gone record `ev edit to=` is refused too (`gone_fields_only`). The receiver stays in the note,
  and `ev past --to <place>` does not list the thing. It works only for a record still here:
  `ev edit <ref> to=<place>` first, then `ev gone <ref> --as give`. Expected: `--to` taken with
  `--gone give` and by `ev gone --as give`, and `to=` editable on a record that was given away.
  Found 2026-12-13 in 0.34.2.
- **`buy link` gives a single-unit record every open unit of the line.** A line of 2 alike cables,
  each recorded on its own: linking the first record (count 1) without `--qty` took both units
  (`→ #… ×2`), and the second was refused with "nothing left to link". Expected: a link takes at
  most the record's own count unless `--qty` says otherwise. Found 2026-12-12 in 0.34.2.
- **`photo add --stdin` ignores `crop` and `rotate` (and any unknown field) without an error.** A
  line `{"ref", "photo", "crop": "0.1,0.1,0.5,0.5", "rotate": 90}` is accepted and the photo is
  attached whole and unturned: the line is read for `ref`, `photo` and `note` only
  (`cli/src/main.rs`). Many photos of one thing each, cropped, therefore take a shell loop of
  `ev photo cut`. Expected: `crop`, `rotate` and `pad` per line, as the options of the same
  names, and a field ev does not know refused with the line's number. Found 2026-12-13 in 0.34.2.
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
- **`--as digitize` takes any photo for the copy, also one that only shows the thing.** The guard
  of `ev gone` (`require_copy`, `core/src/store.rs`) asks for one photo or document on the
  record. That holds for a ticket or a letter, where the photo is the copy; a book with a photo
  of its cover leaves with no warning, though its pages were never scanned, and the original is
  then gone for good. Expected: a way to say a thing still needs its full copy (for example set
  on `ev dispose --as digitize`), so that only a document or a link satisfies the guard and the
  pile shows what is still missing. Found 2026-12-13 in 0.34.2.
- **A due upkeep is not in `ev next`, and it cannot repeat.** A recurring check on a thing (the
  battery of a toy that stands on a shelf, every 6 months) was set with `ev upkeep due <ref>
  --kind inspection --next <date>`. With the date 7 days away, `ev todo` lists it
  (`upkeep_due`), but `ev next`, the one call every session starts with, says nothing, in text
  or JSON, so the reminder is only seen when someone asks for the whole list. And the interval
  lives in the note: after each check the next date has to be worked out and given again with
  `--next`, and forgetting it ends the reminder with no sign. Expected: `ev next` names upkeep
  that is due or past due (under `hints`, as it does a task with a `--due`), and an interval
  (`--every 6m`) from which recording the work sets the next date. Found 2026-12-13 in 0.34.2.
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
