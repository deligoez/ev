# A part of a line that is not one of its units

## Decision

`ev buy link <line> <ref> --part` links a record to a line as a part that came with it and takes
none of its units: a charger sold with eight cells, the case of a set split by `ev buy pack`.

1. **No unit, no price.** The link holds 0 units: the line's open units, `ev buy pack`'s floor
   and the units' share of the price leave it out. `ev show` lists the line under `purchases`
   with `part: true` instead of a quantity, as a kit's part shows its kit's line (spec/kit-purchase.md).
2. **The thing's account ignores it.** A record's `bought` counts unit links only, so a part
   adds nothing to `unaccounted`, and `ev buy pack`'s `short` never proposes it.
3. **An existing link turns into a part in place.** `--part` on a record already linked to the
   line frees the units it held; nothing brought from the line is taken back (an `unlink` would).
4. **`--qty` and `--part` do not go together** (exit 2); `ev buy link` without `--part` on a
   part link makes it a unit link again, as any `ev buy link` on a linked record sets its units.

## Why

A set of eight cells (four AA, four AAA) and a charger, bought as one line, had been split with
`ev buy pack <line> 8` and the cells linked with `--qty`. Linking the charger took one of the
eight units: the line read eight of eight linked, as if the charger were a cell, and the one AAA
cell not recorded yet vanished from the account. A kit (`ev kit purchase`) is the answer for a
set recorded part by part from the start; this line was already split into units, and moving it
to a kit would have meant unlinking every cell.

## Model

No schema change: a part is a `purchase_links` row with `qty` 0. Every reader of `qty` treats 0
as "a part": sums are unchanged by it, `portions::bought` and `short_links` skip it, and the
JSON gives `part: true` (`linked[]` of `ev buy show`, `purchases[]` of `ev show`).

## Not now

- A part's own price (the charger's share of the set): the line's price stays on its units.
- A part on a line that is not in packs: allowed, but a set bought whole is a kit's case.
