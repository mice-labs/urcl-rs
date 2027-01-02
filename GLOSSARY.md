# Glossary

This repo implements [URCL](https://github.com/mice-labs/urcl), and uses its terms
(Command line, Arguments, A URCL, Full Path, Path, Segment, Action, Flag, Caller and the
rest) as urcl's `GLOSSARY.md` defines them at the commit that
[the `urcl` crate's README](crates/urcl/README.md) names, not copied here. A later commit of
urcl may define the terms differently. Terms of this repo's own are added below as they are
resolved (`/mattpocock-skills:domain-modeling`).

## Language

**Program**:
The token of a command line that names the program. It can be any token: empty, starting
with `-`, or not UTF-8. Prose writes it in lowercase, as urcl does; `Program` is its type.
_Avoid_: argv[0], executable, command name

**Flag value**:
What one occurrence of a Flag has after its first `=`, such as `json` in `--format=json`. It
can be empty (`--format=`), which is not the same as no value (`--format`), and need not be
UTF-8. `FlagValue` is its type.
_Avoid_: argument, parameter, option value

**Error**:
Why a command line is not a URCL: the one rule of section 3.2 of the Specification it broke
and, unless there is no Action, the index among its Arguments of the token that broke it.
_Avoid_: failure, diagnostic
