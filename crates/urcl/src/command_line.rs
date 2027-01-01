use std::env;
use std::os::unix::ffi::OsStringExt;

use crate::{Error, Parse};

/// The tokens given to this process, without the one that names the program.
///
/// It owns their octets, so that a [`Parse`] can borrow from them. It exists only on Unix
/// (`cfg(unix)`), where the operating system passes tokens as octets. Elsewhere, such as on
/// Windows, build the tokens as octets yourself, as the UTF-8 octets of each token, and call
/// [`parse`](crate::parse()).
///
/// ```
/// let command_line = urcl::CommandLine::from_env();
/// match command_line.parse() {
///     Ok(parse) => println!("Action: {}", parse.action().as_str()),
///     Err(error) => eprintln!("{error}"),
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandLine(Vec<Vec<u8>>);

impl CommandLine {
    /// Takes the tokens of this process, as [`std::env::args_os`] gives them, and drops the
    /// first, which names the program. A process for which `args_os` gives nothing, not even
    /// that one, has a command line with no tokens.
    pub fn from_env() -> Self {
        Self(env::args_os().skip(1).map(OsStringExt::into_vec).collect())
    }

    /// Finds the Parse of this command line, as [`parse`](crate::parse()) does.
    ///
    /// # Errors
    ///
    /// A command line that does not conform has no Parse, and gives the one [`Error`] that says
    /// why. A token index in it does not count the token that names the program.
    pub fn parse(&self) -> Result<Parse<'_>, Error> {
        let tokens: Vec<&[u8]> = self.0.iter().map(Vec::as_slice).collect();
        crate::parse(&tokens)
    }
}
