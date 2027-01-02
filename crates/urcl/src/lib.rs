#![doc = include_str!("../README.md")]

mod command_line;
mod error;
mod parse;

pub use command_line::CommandLine;
pub use error::Error;
pub use parse::{Action, Flag, FlagValue, FullPath, Path, Program, Segment, Urcl};
