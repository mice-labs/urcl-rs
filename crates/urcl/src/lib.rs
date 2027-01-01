#![doc = include_str!("../README.md")]

#[cfg(unix)]
mod command_line;
mod error;
mod parse;

#[cfg(unix)]
pub use command_line::CommandLine;
pub use error::Error;
pub use parse::{Action, Flag, Parse, Path, Segment, parse};
