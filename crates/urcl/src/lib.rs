//! A library for parsing a URCL command line into its Path, Action and Flags.

mod error;
mod parse;

pub use error::Error;
pub use parse::{Action, Flag, Parse, Path, Segment, parse};
