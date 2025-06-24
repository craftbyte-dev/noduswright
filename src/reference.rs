//! The spec format, written out as a spec.
//!
//! `noduswright format` prints this. It is a working dial as well as the
//! reference: the tests read it, lay it out and check it, so it cannot fall
//! behind what the reader accepts.

/// Every table and every kind of line, with what each field means.
pub const REFERENCE: &str = r#"# A noduswright dial. Lines starting with # are notes; everything else is
# read. Face coordinates run from the bottom left corner of the face, x to
# the right and y up, in whatever unit the dial is made in.

name = "Reference dial"   # used for titles
year = 2025               # the year the dates and solstices are for

[place]
latitude = "52 12 N"      # or 52.2, or "52°12'N"
longitude = "0 7 E"       # east positive; or -2.58, or "2 35 W"
zone = "+00:00"           # the clocks' offset from universal time, no summer time

[plane]
facing = 200.5            # the bearing the face looks towards, from north
tilt = 90                 # 0 a level face, 90 a wall, 180 a ceiling

[gnomon]
foot = [300, 400]         # the point of the face under the nodus
height = 90               # how far the nodus stands off the face
# style = 157             # or the length of the style edge from the centre

[face]
shape = "rectangle"       # from the origin to width and height
width = 600
height = 450
# shape = "circle", with centre = [x, y] and radius = r
# shape = "polygon", with points = [[x, y], ...]

[numerals]
style = "roman"           # or arabic
clock = 12                # or 24
four = "IIII"             # the clockmaker's four, or IV
between = false           # number the half hours too
summer = 1                # a second figure for summer time, so many hours on

[drawing]
units = "mm"              # m, cm, mm, in or none
margin = 10               # space round the face
numbers = true            # write the hour figures
date_labels = false       # name the declination lines
construction = false      # draw the substyle and mark the foot

# Hour lines of apparent solar time, every so many minutes.
[[lines]]
kind = "hours"
from = "09:00"
to = "17:00"
every = 60
extent = "dates"          # between the solstices; or style, from the centre
correction = false        # true turns the lines by the longitude correction

# Clock time as the figure of eight the shadow traces through the year.
[[lines]]
kind = "mean"
from = "12:00"
to = "12:00"
clock = "zone"            # or local, the place's own mean time
half = "both"             # or rising or falling, half the year

# The path of the shadow on given days.
[[lines]]
kind = "declinations"
set = "solstices"         # or zodiac, or months
values = [10.0]           # declinations of the sun in degrees
dates = ["05-01"]         # a month and day in the year, or a full date

# Hours counted from sunset, from sunrise, and twelfths of the daylight.
[[lines]]
kind = "italian"
from = 19
to = 23

[[lines]]
kind = "babylonian"
from = 2
to = 5

[[lines]]
kind = "temporary"
from = 5
to = 9

# Where the sun stands: its altitude and its bearing. A line with
# kind = "horizon" and nothing else draws the horizon line.
[[lines]]
kind = "altitude"
values = [40, 50]

[[lines]]
kind = "azimuth"
values = [180, 210]
"#;
