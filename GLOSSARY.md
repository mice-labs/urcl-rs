# Glossary

This repo implements [URCL](https://github.com/mice-labs/urcl), and uses its terms
(Command line, Arguments, A URCL, Full Path, Path, Segment, Action, Flag, Caller and the
rest) as urcl's `GLOSSARY.md` defines them at the commit that
[the `urcl` crate's README](crates/urcl/README.md) names, not copied here. A later commit of
urcl may define the terms differently. The terms of OpenURCL (Label, Shape, Status node and
Conforming, of a Schema) are likewise as [open-urcl's glossary][open-urcl-glossary] defines
them at the commit linked. Terms of this repo's own are added below as they are resolved
(`/mattpocock-skills:domain-modeling`).

[open-urcl-glossary]: https://github.com/mice-labs/open-urcl/blob/528da8c2d4e7c9965e49e162521b37a124cc6e0ed256d599160fe51fb0d6700d/GLOSSARY.md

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
Why parsing an input gave no result. For a command line, it is the one rule of section 3.2
of the Specification it broke and, unless there is no Action, the index among its Arguments
of the token that broke it. For a Schema in OpenURCL, it is every Violation found and every
part that could not be checked, such as a reference that parsing does not follow.
_Avoid_: failure, diagnostic

**Violation**:
One rule of section 5 of `OPENURCL.md` that a Schema in OpenURCL breaks, and where in the
document it breaks it. A part that could not be checked is not a Violation, since the Schema
may conform.
_Avoid_: issue, problem, error (for one broken rule)
