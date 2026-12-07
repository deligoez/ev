Draft for the next release.

## Photos and the mouse in `ev ui` over SSH and inside a multiplexer

Run over SSH inside the herdr multiplexer, `ev ui` showed a narrow photo but never a wide one,
and after such a photo mouse clicks stopped reaching it until it was restarted. In a terminal
without herdr everything worked. A kitty picture is sent as raw pixels, fitted to the pane, in
4 KB pieces; a wide photo full screen is 5 to 10 MB of them, and herdr dropped a transmission
much past 4 MB, losing the mouse mode with it.

`ev ui` now keeps a photo to about 3 MB of kitty data when it runs over SSH (`SSH_CONNECTION`
or `SSH_TTY`) or inside herdr (`HC_TERMINAL_SOCKET`): a photo that would send more is sent with
fewer pixels and the terminal scales it up to the same cells, slightly softer and much faster
over a network. In a terminal of its own a photo keeps every pixel. This needs ratatui-image
12.0.0, whose kitty placements give their size in cells.

And after every frame that sends a new picture, `ev ui` turns mouse capture on again, so a
multiplexer that loses it on a picture no longer leaves `ev ui` deaf to clicks.

The marked photo series' grid (`m`, then `g`) sends every tile on screen in the same frame, so
there the tiles share one photo's budget between them.

A photo smaller than the pane is no longer enlarged when it is opened: `ev ui` decoded every
photo to 1,600 pixels a side, a small one too, and kept and sent it at that size.

## Units used up before they were recorded

A pack of twenty cells with seventeen recorded and three used before the tour had no one-step
record: `ev add --of` with `--gone` was refused, so the three were added to a place they were
not in and then marked gone, two events for one fact. `ev add --of <ref> --gone used --qty 3`
now adds them as a gone portion of the same thing, in no place, and the purchase account counts
them.

## A pack set after a link

A line linked to a thing as one unit and then sized with `ev buy pack <line> 20` kept its link
at one unit, and the account read "bought 1, 16 too many" until the link was made again by
hand. `ev buy pack` now lists such links under `short`, each with what its thing stands for and
the `ev buy link … --qty` that raises it. It does not raise them itself: which record the units
belong to is the person's call.

## A part of a set that is not one of its units

A charger sold with eight cells, its line split with `ev buy pack <line> 8` and the cells linked
by their counts, had nowhere to go: linking the charger took one of the eight units, the line
read eight of eight linked as if the charger were a cell, and a cell not recorded yet dropped
out of the account. `ev buy link <line> <ref> --part` links such a part with no unit of its own:
the line, the thing's account and `ev buy pack`'s `short` leave it out, and `ev show` and `ev buy
show` say it came with the line. Run on a record already linked, it frees the unit it took and
leaves what was brought from the line where it is.

## Product pictures move with the data directory (schema 38)

Photos and documents have been kept relative to the database since schema 29, but the product
pictures an adapter saves under `purchases/` kept the absolute path they were imported with.
Once the data directory moved to a machine with another home directory, every one of them named
a file that no longer existed: bringing a picture to its thing failed, and taking one back
silently found nothing. `ev buy import` now keeps such a `file` relative to the data directory,
and every output gives it as a full path under the current one.

Schema 38 rewrites what was stored before. The stored path names the old machine, so it cannot
be cut at the current data directory: for each picture, the migration keeps the longest tail of
the path that starts with `purchases/` and exists beside the database, and leaves a path with
no such file as it was. It writes exactly what an import now writes, so running the adapter
again adds nothing, and two rows of one line that become the same (one picture imported on both
machines) are folded into one, keeping where it was brought.
