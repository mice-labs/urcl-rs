use std::collections::HashMap;
use std::str::{self, Utf8Error};

use crate::{CommandLine, Error};

/// A URCL, which is a command line that conforms: its program, its Path, its Action and its
/// Flags.
///
/// It borrows the octets of the [`CommandLine`] it was found from, with no decoding and no
/// normalisation.
///
/// It has no equality: two URCLs that differ only in the order of Flags with different names
/// mean the same, and a comparison of what they hold would tell them apart.
#[derive(Debug, Clone)]
pub struct Urcl<'a> {
    full_path: FullPath<'a>,
    action: Action<'a>,
    flags: Vec<Flag<'a>>,
}

impl<'a> Urcl<'a> {
    /// The program.
    pub fn program(&self) -> Program<'a> {
        self.full_path.program()
    }

    /// The Path, which is empty when the command line names the CLI itself.
    pub fn path(&self) -> &Path<'a> {
        self.full_path.path()
    }

    /// The Full Path: the program and the Path together.
    pub fn full_path(&self) -> &FullPath<'a> {
        &self.full_path
    }

    /// The Action.
    pub fn action(&self) -> Action<'a> {
        self.action
    }

    /// The Flags, one for each name, in order of first appearance. The order of Flags with
    /// different names means nothing; the order of the occurrences of one name does.
    pub fn flags(&self) -> &[Flag<'a>] {
        &self.flags
    }

    /// The Flag with this name, given without the leading `--`, or `None` when the command
    /// line has no such Flag.
    pub fn flag(&self, name: &str) -> Option<&Flag<'a>> {
        self.flags.iter().find(|flag| flag.name == name)
    }
}

/// The program and the Path of a URCL, which together name a Resource with the CLI it belongs
/// to. With an empty Path it is the program alone, and names the CLI itself.
///
/// It has no equality: two Full Paths can name one Resource, as `snailbox inbox bob` and
/// `./snailbox inbox bob` can, and this crate does not say when two programs are the same CLI.
#[derive(Debug, Clone)]
pub struct FullPath<'a> {
    program: Program<'a>,
    path: Path<'a>,
}

impl<'a> FullPath<'a> {
    /// The program, as given.
    pub fn program(&self) -> Program<'a> {
        self.program
    }

    /// The Path, which can be empty.
    pub fn path(&self) -> &Path<'a> {
        &self.path
    }
}

/// The token that names the program of a command line. It can be any token: empty, starting
/// with `-`, or not UTF-8.
#[derive(Debug, Clone, Copy)]
pub struct Program<'a>(&'a [u8]);

impl<'a> Program<'a> {
    /// The octets of the program, as given.
    pub fn as_bytes(&self) -> &'a [u8] {
        self.0
    }

    /// The text of the program.
    ///
    /// # Errors
    ///
    /// A program whose octets are not UTF-8 gives a [`Utf8Error`].
    pub fn to_str(&self) -> Result<&'a str, Utf8Error> {
        str::from_utf8(self.0)
    }
}

/// The Segments of a command line, which together name a Resource of the CLI the command line
/// is given to. A [`FullPath`] also holds the program.
#[derive(Debug, Clone)]
pub struct Path<'a>(Vec<Segment<'a>>);

impl<'a> Path<'a> {
    /// The Segments, in order.
    pub fn segments(&self) -> &[Segment<'a>] {
        &self.0
    }
}

/// One token of a Path: one or more octets, not starting with `-`.
#[derive(Debug, Clone, Copy)]
pub struct Segment<'a>(&'a [u8]);

impl<'a> Segment<'a> {
    /// The octets of the Segment, as given.
    pub fn as_bytes(&self) -> &'a [u8] {
        self.0
    }

    /// The text of the Segment.
    ///
    /// # Errors
    ///
    /// A Segment whose octets are not UTF-8 gives a [`Utf8Error`].
    pub fn to_str(&self) -> Result<&'a str, Utf8Error> {
        str::from_utf8(self.0)
    }
}

/// The word in a command line that says what is done to the Resource its Path names.
#[derive(Debug, Clone, Copy)]
pub struct Action<'a>(&'a str);

impl<'a> Action<'a> {
    /// The text of the Action.
    pub fn as_str(&self) -> &'a str {
        self.0
    }
}

/// Every occurrence of one Flag name in a command line.
#[derive(Debug, Clone)]
pub struct Flag<'a> {
    name: &'a str,
    occurrences: Vec<Option<FlagValue<'a>>>,
}

impl<'a> Flag<'a> {
    /// The name, without the leading `--`.
    pub fn name(&self) -> &'a str {
        self.name
    }

    /// The occurrences of the name, in order: a value, which can be empty (`--name=`), or
    /// `None` for no value (`--name`).
    pub fn occurrences(&self) -> &[Option<FlagValue<'a>>] {
        &self.occurrences
    }
}

/// What one occurrence of a Flag has after its first `=`: zero or more octets of any kind.
#[derive(Debug, Clone, Copy)]
pub struct FlagValue<'a>(&'a [u8]);

impl<'a> FlagValue<'a> {
    /// The octets of the value, as given.
    pub fn as_bytes(&self) -> &'a [u8] {
        self.0
    }

    /// The text of the value.
    ///
    /// # Errors
    ///
    /// A value whose octets are not UTF-8 gives a [`Utf8Error`].
    pub fn to_str(&self) -> Result<&'a str, Utf8Error> {
        str::from_utf8(self.0)
    }
}

impl CommandLine {
    /// Reads this command line as a URCL, which it is when it conforms.
    ///
    /// # Errors
    ///
    /// A command line that does not conform gives the one [`Error`] that says why.
    pub fn parse(&self) -> Result<Urcl<'_>, Error> {
        let positional_count = self
            .arguments
            .iter()
            .take_while(|token| !token.starts_with(b"-"))
            .count();
        let (positional, rest) = self.arguments.split_at(positional_count);

        let (last, before) = positional.split_last().ok_or(Error::NoAction)?;
        let action = as_name(last).ok_or(Error::ActionNotAName {
            index: before.len(),
        })?;
        if let Some(index) = before.iter().position(Vec::is_empty) {
            return Err(Error::EmptySegment { index });
        }
        let occurrences = rest
            .iter()
            .enumerate()
            .map(|(offset, token)| {
                flag_occurrence(token).ok_or(Error::NotAFlag {
                    index: positional_count + offset,
                })
            })
            .collect::<Result<Vec<_>, _>>()?;

        Ok(Urcl {
            full_path: FullPath {
                program: Program(&self.program),
                path: Path(before.iter().map(|token| Segment(token)).collect()),
            },
            action: Action(action),
            flags: group_by_name(occurrences),
        })
    }
}

fn as_name(octets: &[u8]) -> Option<&str> {
    let text = str::from_utf8(octets).ok()?;
    let matches = text.starts_with(|first: char| first.is_ascii_lowercase())
        && text
            .bytes()
            .all(|octet| matches!(octet, b'a'..=b'z' | b'0'..=b'9' | b'-'));
    matches.then_some(text)
}

fn flag_occurrence(token: &[u8]) -> Option<(&str, Option<FlagValue<'_>>)> {
    let body = token.strip_prefix(b"--")?;
    let (before_value, value) = match body.iter().position(|&octet| octet == b'=') {
        Some(equals) => (&body[..equals], Some(FlagValue(&body[equals + 1..]))),
        None => (body, None),
    };
    Some((as_name(before_value)?, value))
}

fn group_by_name<'a>(occurrences: Vec<(&'a str, Option<FlagValue<'a>>)>) -> Vec<Flag<'a>> {
    let mut flags: Vec<Flag<'a>> = Vec::new();
    // A scan of `flags` per occurrence would be quadratic in the distinct names, and the
    // Caller who chooses them is untrusted.
    let mut position_of: HashMap<&'a str, usize> = HashMap::new();
    for (name, value) in occurrences {
        let position = *position_of.entry(name).or_insert(flags.len());
        if position == flags.len() {
            flags.push(Flag {
                name,
                occurrences: Vec::new(),
            });
        }
        flags[position].occurrences.push(value);
    }
    flags
}
