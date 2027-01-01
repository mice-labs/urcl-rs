use std::collections::HashMap;
use std::str;

use crate::Error;

/// What a conforming command line breaks down into: its Path, its Action and its Flags.
///
/// It borrows the octets of the tokens it was found from, with no decoding and no
/// normalisation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parse<'a> {
    path: Path<'a>,
    action: Action<'a>,
    flags: Vec<Flag<'a>>,
}

impl<'a> Parse<'a> {
    /// The Path, which is empty when the command line names the CLI itself.
    pub fn path(&self) -> &Path<'a> {
        &self.path
    }

    /// The Action.
    pub fn action(&self) -> Action<'a> {
        self.action
    }

    /// The Flags, one for each name, in order of first appearance.
    pub fn flags(&self) -> &[Flag<'a>] {
        &self.flags
    }

    /// The Flag with this name, given without the leading `--`, or `None` when the command
    /// line has no such Flag.
    pub fn flag(&self, name: &str) -> Option<&Flag<'a>> {
        self.flags.iter().find(|flag| flag.name == name)
    }
}

/// The Segments of a command line, which together name a Resource.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Path<'a>(Vec<Segment<'a>>);

impl<'a> Path<'a> {
    /// The Segments, in order.
    pub fn segments(&self) -> &[Segment<'a>] {
        &self.0
    }
}

/// One token of a Path: one or more octets, not starting with `-`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Segment<'a>(&'a [u8]);

impl<'a> Segment<'a> {
    /// The octets of the Segment, as given.
    pub fn as_bytes(&self) -> &'a [u8] {
        self.0
    }

    /// The text of the Segment, or `None` when its octets are not UTF-8.
    pub fn to_str(&self) -> Option<&'a str> {
        str::from_utf8(self.0).ok()
    }
}

/// The word in a command line that says what is done to the Resource its Path names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Action<'a>(&'a str);

impl<'a> Action<'a> {
    /// The text of the Action.
    pub fn as_str(&self) -> &'a str {
        self.0
    }
}

/// Every occurrence of one Flag name in a command line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Flag<'a> {
    name: &'a str,
    occurrences: Vec<Option<&'a [u8]>>,
}

impl<'a> Flag<'a> {
    /// The name, without the leading `--`.
    pub fn name(&self) -> &'a str {
        self.name
    }

    /// The occurrences of the name, in order: the octets of a value, which can be empty
    /// (`--name=`), or `None` for no value (`--name`).
    pub fn occurrences(&self) -> &[Option<&'a [u8]>] {
        &self.occurrences
    }
}

/// Finds the Parse of a command line, given its tokens without the one that names the program.
///
/// # Errors
///
/// A command line that does not conform has no Parse, and gives the one [`Error`] that says why.
pub fn parse<'a>(tokens: &[&'a [u8]]) -> Result<Parse<'a>, Error> {
    let positional_count = tokens
        .iter()
        .take_while(|token| !token.starts_with(b"-"))
        .count();
    let (positional, rest) = tokens.split_at(positional_count);

    let (last, before) = positional.split_last().ok_or(Error::NoAction)?;
    let action = as_name(last).ok_or(Error::ActionNotAName {
        index: before.len(),
    })?;
    if let Some(index) = before.iter().position(|token| token.is_empty()) {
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

    Ok(Parse {
        path: Path(before.iter().map(|&token| Segment(token)).collect()),
        action: Action(action),
        flags: group_by_name(occurrences),
    })
}

fn as_name(octets: &[u8]) -> Option<&str> {
    let text = str::from_utf8(octets).ok()?;
    let matches = text.starts_with(|first: char| first.is_ascii_lowercase())
        && text
            .bytes()
            .all(|octet| matches!(octet, b'a'..=b'z' | b'0'..=b'9' | b'-'));
    matches.then_some(text)
}

fn flag_occurrence(token: &[u8]) -> Option<(&str, Option<&[u8]>)> {
    let body = token.strip_prefix(b"--")?;
    let (before_value, value) = match body.iter().position(|&octet| octet == b'=') {
        Some(equals) => (&body[..equals], Some(&body[equals + 1..])),
        None => (body, None),
    };
    Some((as_name(before_value)?, value))
}

fn group_by_name<'a>(occurrences: Vec<(&'a str, Option<&'a [u8]>)>) -> Vec<Flag<'a>> {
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
