//! noduswright sets out sundials.
//!
//! Given where a dial stands, which way its face looks and where the tip of
//! its gnomon is, it works out where the shadow falls at every hour and on
//! every date, and draws the lines a dial maker cuts or paints.

pub mod analemma;
pub mod analemmatic;
pub mod angle;
pub mod check;
pub mod cli;
pub mod coord;
pub mod counted;
pub mod curves;
pub mod decline;
pub mod dial;
pub mod error;
pub mod export;
pub mod face;
pub mod geom;
pub mod gnomon;
pub mod hours;
pub mod layout;
pub mod lit;
pub mod numerals;
pub mod place;
pub mod plane;
pub mod read;
pub mod reference;
pub mod shepherd;
pub mod sizing;
pub mod sky;
pub mod skylines;
pub mod spec;
pub mod sun;
pub mod svg;
pub mod time;
