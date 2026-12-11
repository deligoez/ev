# Bugs and rough edges

Collected while using `ev`; fixed in batches, not one release per bug. An entry names what
happened, where, and what was expected. Fixed entries move to the release notes of the version
that fixes them.

## Open

- **`ev next` starts an in-progress task at a place already counted.** A task in progress lists
  nine drawers; three are counted (toured) and one is being counted (`ev progress` says so).
  `ev next --text` still puts the first counted drawer first, marked `[counted]`, with its full
  contents and while-there list, so a fresh session would start there instead of at the drawer
  being counted. Expected: the next place is one being counted, then one not counted yet;
  counted places are left out of the task's places or shown apart. Related: nothing shows how
  many of a task's places are left (the task's title said "9 drawers" with 5 left); `ev next`
  could say "5 of 9 left" itself.

- **A root the inventory never inflects is still cut to a shorter written word.** `kapı` →
  `kap`, `veri` → `ver`, `mini` → `min`, `yani` → `yan`, `boya` → `boy`, `powerline` →
  `power`: the word reads as that word plus a valid ending (`kap`+`ı`), and no other written
  form of it shows it is a root. The cases the inventory does show (`altın`, `ünite`, `pense`,
  `cıvata`) and those an ending cannot follow (`varta`, `sabun`, `güneş`, `türkiye`) were fixed
  in v0.18.0. Expected: a root stays whole. The rest needs a dictionary and waits for
  Çözgü's embeddable core. Measure with `tools/measure/stems.py` (1,736/1,919 after the fix).
