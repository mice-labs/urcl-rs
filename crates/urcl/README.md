# urcl

Parses a command line into a URCL: its program, its Path, its Action and its Flags.

URCL (Uniform Resource Command Line) is an open convention for how a command line names a
Resource and the Action taken on it. This crate implements section 3 of the Specification,
as it stands at commit `6ae8f1249f3c1be588b0726ed3b364a7296904aee61c949be1537ae5613962c9`
of [mice-labs/urcl](https://github.com/mice-labs/urcl). A later commit may differ. The terms
here, such as Arguments and Full Path, are those of that commit's `GLOSSARY.md`, except for
program, Flag value and Error, which
[this repository's glossary](https://github.com/mice-labs/urcl-rs/blob/main/GLOSSARY.md)
defines. In the command line `snailbox inbox bob list --unread`, for example, the program is
`snailbox` and the Arguments are the four tokens after it. It conforms, so it is a URCL.

The crate for OpenURCL will share this repository.

## Usage

`CommandLine::new` takes a program and its Arguments as octets, and owns them. `parse` then
returns a `Urcl` that borrows from the `CommandLine`, or the one `Error` that says which
rule of section 3.2 of the Specification the command line breaks and, except when it has no
Action, at which token. That index counts the Arguments from 0, and not the program.

```rust
use urcl::{CommandLine, Error};

let arguments = ["inbox", "bob", "list", "--format=json", "--unread"];
let command_line = CommandLine::new("snailbox", arguments);
let urcl = command_line.parse().expect("the command line conforms");

assert_eq!(urcl.program().to_str(), Ok("snailbox"));
let segments: Result<Vec<&str>, _> = urcl
    .path()
    .segments()
    .iter()
    .map(|segment| segment.to_str())
    .collect();
assert_eq!(segments, Ok(vec!["inbox", "bob"]));
let full_path = urcl.full_path();
assert_eq!(full_path.program().to_str(), Ok("snailbox"));
assert_eq!(full_path.path().segments().len(), 2);
assert_eq!(urcl.action().as_str(), "list");

let format = urcl.flag("format").expect("the command line gives `--format`");
assert!(matches!(format.occurrences(), [Some(value)] if value.to_str() == Ok("json")));
let unread = urcl.flag("unread").expect("the command line gives `--unread`");
assert_eq!(unread.occurrences(), [None]);

let not_conforming = CommandLine::new("snailbox", ["--unread", "inbox"]);
assert_eq!(not_conforming.parse().unwrap_err(), Error::NoAction);
```

The program, which can be any token, a Segment and a Flag value hold octets, which need not
be text. Each is a type of its own, and is read in the same two ways: `as_bytes` gives its
octets as given, and `to_str` gives its text, or an error when the octets are not UTF-8.

A Path names a Resource only among those of one CLI. `full_path` gives the Full Path, the
program and the Path together, which names the Resource with the CLI it belongs to:
`snailbox inbox bob` in the example above. With an empty Path it is the program alone. Two
Full Paths can name one Resource, as `snailbox inbox bob` and `./snailbox inbox bob` can.
This crate does not say when two programs are the same CLI, so a `FullPath` has no equality.

Every Flag name appears once in `flags`, with each occurrence in order: a value, which can
be empty (`--name=`), or no value (`--name`). `occurrences` gives them all, and `values`
only the values. The names are in order of first appearance, but the order of Flags with
different names means nothing. That is why a `Urcl` has no equality.

Two programs, Paths, Segments, Actions, Flags or Flag values can be compared with `==`. Two
programs, Segments, Actions or Flag values are equal when their octets, as given, are. Two
Paths are equal when they have equal Segments in the same order. Two Flags are equal when
they have the same name and equal occurrences in the same order, so `--name` is not equal to
`--name=`. Whether two programs are equal does not settle whether they are the same CLI.

## The process's own command line, on Unix only

`CommandLine::from_env` takes the command line of the running process, its program included.
It exists only where the operating system passes tokens as octets, which is on Unix. Where
`cfg(unix)` is false, as on Windows, give the tokens to `CommandLine::new` yourself, as the
UTF-8 octets of each.
