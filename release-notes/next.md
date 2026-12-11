Draft for the next release.

## One order for a task's places, with their count

v0.34.1 put the place being counted first in `ev next`'s details, but the task's own list of
places, the bullets of the text and `task.nodes` in its JSON, kept the order they were recorded
in and still began at a counted drawer; a session reading either started there. The order to
pick up (being counted, not counted, counted) is now the task's own, so every list of its places
follows it, `ev task list` and `ev task show` too.

The bullets also carry each place's mark (`[being counted]`, `[counted]`, …), and a task with
several places says how many are counted: "1 of 3 places counted", `places_counted` in JSON. It
is a count and not what is left of the task: a task of labels on counted drawers is not done
when they are all counted.
