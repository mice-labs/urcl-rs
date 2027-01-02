#[cfg(unix)]
use std::{env, os::unix::ffi::OsStringExt};

use crate::{Error, Urcl, parse};

/// A program and its Arguments, the tokens after the one that names the program.
///
/// It owns their octets, and need not conform: [`parse`](Self::parse) finds whether it does.
///
/// It has no equality: two command lines that conform and differ only in the order of Flags with
/// different names mean the same, and a comparison of their tokens would tell them apart.
#[derive(Debug)]
pub struct CommandLine {
    program: Vec<u8>,
    arguments: Vec<Vec<u8>>,
}

impl CommandLine {
    /// Makes a command line from the octets of a program and of each of its Arguments. Any
    /// token will do as the program. A `&str` or a `String` stands for its UTF-8 octets.
    pub fn new(
        program: impl Into<Vec<u8>>,
        arguments: impl IntoIterator<Item = impl Into<Vec<u8>>>,
    ) -> Self {
        Self {
            program: program.into(),
            arguments: arguments.into_iter().map(Into::into).collect(),
        }
    }

    /// Takes the command line of this process, as [`std::env::args_os`] gives it. A process for
    /// which `args_os` gives nothing, not even a program, has an empty program and no Arguments.
    ///
    /// It exists only on Unix (`cfg(unix)`), where the operating system passes tokens as octets.
    /// Elsewhere, such as on Windows, give the tokens to [`new`](Self::new) yourself, as the
    /// UTF-8 octets of each.
    ///
    /// ```
    /// let command_line = urcl::CommandLine::from_env();
    /// match command_line.parse() {
    ///     Ok(urcl) => println!("Action: {}", urcl.action().as_str()),
    ///     Err(error) => eprintln!("{error}"),
    /// }
    /// ```
    #[cfg(unix)]
    pub fn from_env() -> Self {
        let mut tokens = env::args_os().map(OsStringExt::into_vec);
        let program = tokens.next().unwrap_or_default();
        Self::new(program, tokens)
    }

    /// Reads this command line as a URCL, which it is when it conforms.
    ///
    /// # Errors
    ///
    /// A command line that does not conform gives the one [`Error`] that says why.
    pub fn parse(&self) -> Result<Urcl<'_>, Error> {
        parse::parse(&self.program, &self.arguments)
    }
}
