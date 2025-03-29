//! The errors a run of the tool can end with.

use std::fmt::Display;
use std::path::Path;

use crate::face::FaceError;
use crate::place::PlaceError;
use crate::plane::PlaneError;
use crate::spec::SpecError;
use crate::time::TimeError;

/// Anything that stops a command.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Spec(#[from] SpecError),
    #[error(transparent)]
    Time(#[from] TimeError),
    #[error(transparent)]
    Place(#[from] PlaceError),
    #[error(transparent)]
    Plane(#[from] PlaneError),
    #[error(transparent)]
    Face(#[from] FaceError),
    /// A command line option that could be read but not used.
    #[error("{option}: {message}")]
    Option {
        option: &'static str,
        message: String,
    },
    /// A file that could not be written.
    #[error("{path}: {message}")]
    File { path: String, message: String },
    /// Standard output went away.
    #[error("writing the output: {0}")]
    Output(#[from] std::io::Error),
}

impl Error {
    /// A problem with the value given for an option.
    pub fn option(option: &'static str, message: impl Display) -> Error {
        Error::Option {
            option,
            message: message.to_string(),
        }
    }

    /// A problem with a file.
    pub fn file(path: &Path, message: impl Display) -> Error {
        Error::File {
            path: path.display().to_string(),
            message: message.to_string(),
        }
    }
}

/// The result of a command.
pub type Result<T> = std::result::Result<T, Error>;
