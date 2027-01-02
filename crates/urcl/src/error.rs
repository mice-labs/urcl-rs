use std::fmt;

/// Why a command line is not a URCL: the rule of section 3.2 of the Specification it broke and,
/// unless [`NoAction`](Self::NoAction), at which token.
///
/// When it broke several rules, this is the first in the order of that section's steps, and
/// within one step the one at the lowest index. An index counts the Arguments from 0, and does
/// not count the program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// There is no Action: the command line has no Arguments, or the first one starts with `-`.
    NoAction,
    /// The last positional token, which is the Action, is not a name.
    ActionNotAName { index: usize },
    /// A Segment is empty.
    EmptySegment { index: usize },
    /// A token after the Action is not a Flag.
    NotAFlag { index: usize },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoAction => write!(
                f,
                "the command line has no Action: its Arguments must start with a token that \
                 does not start with `-`"
            ),
            Self::ActionNotAName { index } => write!(
                f,
                "the Action, the token at index {index} of the Arguments, is not a name: a \
                 lowercase letter a-z, then any number of lowercase letters, digits and `-`"
            ),
            Self::EmptySegment { index } => {
                write!(f, "the Segment at index {index} of the Arguments is empty")
            }
            Self::NotAFlag { index } => write!(
                f,
                "the token at index {index} of the Arguments is not a Flag: `--` and a name, \
                 then optionally `=` and a value"
            ),
        }
    }
}

impl std::error::Error for Error {}
