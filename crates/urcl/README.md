# urcl

Finds the Parse of a URCL command line: its Path, its Action and its Flags.

URCL (Uniform Resource Command Line) is an open convention for how a command line names a
Resource and the Action taken on it. This crate implements section 3 of the Specification,
as it stands at commit `f6cfe5b6796423162088e428af7c2fbf7d510a5ab38c4ec84369b2cb8a8d72a6`
of [mice-labs/urcl](https://github.com/mice-labs/urcl). A later commit may differ. The terms
here, such as Segment and Flag, are those of that commit's `GLOSSARY.md`.

The crate for OpenURCL will share this repository.

## Usage

`parse` takes the tokens of a command line as octets, without the token that names the
program. It returns a `Parse` that borrows from them, or the one `Error` that says which
rule of section 3.2 of the Specification the command line breaks and, except when it has no
Action, at which token.

```rust
let tokens: [&[u8]; 5] = [b"inbox", b"bob", b"list", b"--format=json", b"--unread"];
let parse = urcl::parse(&tokens).expect("the tokens are a conforming command line");

let segments: Vec<&str> = parse
    .path()
    .segments()
    .iter()
    .filter_map(|segment| segment.to_str())
    .collect();
assert_eq!(segments, ["inbox", "bob"]);
assert_eq!(parse.action().as_str(), "list");

let format = parse.flag("format").expect("the command line gives `--format`");
assert_eq!(format.occurrences(), [Some(&b"json"[..])]);
let unread = parse.flag("unread").expect("the command line gives `--unread`");
assert_eq!(unread.occurrences(), [None]);

let not_conforming = urcl::parse(&[b"--unread".as_slice(), b"inbox"]);
assert_eq!(not_conforming, Err(urcl::Error::NoAction));
```

A Segment holds octets, which need not be text, so `to_str` returns `None` for one that is
not UTF-8. Every Flag name appears once in `flags`, in order of first appearance, with each
occurrence: the octets of its value, which can be empty (`--name=`), or no value (`--name`).

## `CommandLine`, on Unix only

`CommandLine` holds the tokens given to the running process, without the one that names the
program, and exists only where the operating system passes them as octets, which is on Unix.
Where `cfg(unix)` is false, as on Windows, it does not exist: build the tokens as octets
yourself, such as the UTF-8 octets of each token, and call `parse`. UTF-16 octets, which is
how Windows holds a token, fail with `Error::ActionNotAName`.
