# noduswright

noduswright sets out sundials. Give it where the dial will stand, which way
its face looks and where the tip of the gnomon is. It works out where the
shadow falls at every hour and on every date, and draws the lines at full
size for cutting, painting or carving.

It handles a face on any plane: horizontal, a wall facing any way, a
reclining or leaning slab, or polar and equatorial faces. It also lays out
the analemmatic dial on the ground and the shepherd's pillar dial.

```
cargo build --release
./target/release/noduswright layout examples/church-porch.toml
```

## Commands

| Command | What it is for |
| --- | --- |
| `sun` | the sun through one day at a place, and when it is on a given face |
| `plane` | how a polar style stands on a face: style height, substyle, longitude difference |
| `lit` | when the sun is on a face through the year, before choosing a wall |
| `decline` | which way a wall faces, from the shadow of a pin on a board held square to it |
| `new` | a starter spec for a face, with the gnomon sized to fit it |
| `format` | the spec format, written out as a working dial |
| `table` | the angles to set out each hour line from the centre, as text or CSV |
| `layout` | every line of a dial described in a spec file |
| `svg` | the dial drawn at full size, with construction lines if wanted |
| `export` | every point as CSV, JSON or layered DXF |
| `gnomon` | the gnomon plate, drawn flat as a cutting template |
| `check` | lines that will miss the face, a gnomon the wrong size, crowded numbers |
| `read` | the time and date from where a shadow falls |
| `eot` | the equation of time table for a plaque beside the dial |
| `analemmatic` | the ellipse and date scale of an analemmatic dial |
| `shepherd` | the hour curves of a pillar dial, unrolled |

`noduswright help <command>` lists a command's options.

## Describing a dial

A dial is a TOML file. Face coordinates run from the bottom left corner of
the face, `x` to the right and `y` up, in whatever unit the dial is made
in.

```toml
name = "Church porch"

[place]
latitude = "52 12 N"
longitude = "0 7 E"
zone = "+00:00"

[plane]
facing = 200.5   # the bearing the face looks towards
tilt = 90        # 0 is level, 90 a wall

[gnomon]
foot = [300, 400]   # the point of the face under the nodus
height = 90         # how far the nodus stands off the face

[face]
shape = "rectangle"   # or circle with centre and radius, or polygon with points
width = 600
height = 450

[numerals]
style = "roman"
clock = 12

[[lines]]
kind = "hours"
from = "09:00"
to = "17:00"

[[lines]]
kind = "declinations"
set = "solstices"   # or zodiac, or values = [...], or dates = [...]
```

Latitudes and longitudes can be written as decimals or in degrees and
minutes, with or without hemisphere letters. `noduswright format` prints
every field with what it means, and `noduswright new` writes a spec for a
face to start from.

The gnomon can be given by the length of its style edge instead of the
height of the nodus. The `[drawing]` table sets the unit, the margin and
what is drawn; the `svg` command's options override it. `[numerals]` takes
`summer = 1` for a second ring of figures in summer time.

### Kinds of line

- `hours`: apparent solar time. By default each line runs between the
  solstice lines, the stretch the nodus reaches. With `extent = "style"` it
  runs from the centre of the dial, as a long polar style throws it. With
  `correction = true` the lines are turned by the longitude correction to
  keep zone time, all but the equation of time.
- `mean`: clock time, drawn as the figure of eight the shadow traces at
  that time through the year. `clock = "zone"` includes the longitude
  correction; `clock = "local"` keeps the place's own mean time. `half`
  draws only the `rising` or `falling` half of the year.
- `declinations`: the path of the shadow on given days: the solstices, the
  zodiac, the first of each month, chosen declinations or dates.
- `italian`, `babylonian`: hours counted from sunset and from sunrise.
- `temporary`: the daylight split into twelve equal hours.
- `altitude`, `azimuth`, `horizon`: where the sun stands rather than when.

## How it works

The sun's declination and the equation of time come from the low precision
series in Meeus. With the hour angle fixed, the sun's direction is linear
in the tangent of its declination. So the stretch of an hour line that the
sun can reach on the face, above the horizon and in front of the plane, is
found exactly rather than by sampling. Curved lines are sampled and their
ends found by bisection, then cut to the outline of the face.

A curve is sampled coarsely and then halved wherever it strays from its
chord by more than a fraction of the face, so tight bends get the points
they need and straight runs do not.

The tests check the drawing against the sky rather than against itself.
Every point of every example is traced back through the nodus to the sun
that would throw it, and its hour angle and declination must match the line
it is on.

## Examples

`examples/` has eight dials: a declining church porch, a round garden dial
with zodiac lines and a noon figure of eight, a Cornish garden dial that
keeps the clocks, a Venetian wall with Italian and Babylonian hours, a north
facing wall in Sydney, a reclining slate with a five sided face, a plinth
slate with month and altitude lines, and a polar dial. CI checks each one
and keeps the drawings.

## Development

The tests live under `tests/`. CI runs rustfmt, clippy and the tests on
Linux, macOS and Windows, and keeps line coverage above 90%.

```
cargo test
cargo llvm-cov --summary-only
```
