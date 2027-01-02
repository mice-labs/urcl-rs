# Glossary

This repo implements [URCL](https://github.com/mice-labs/urcl), and uses its terms
(Conforming, Path, Segment, Action, Flag and the rest) as urcl's `GLOSSARY.md` defines them
at the commit that [the `urcl` crate's README](crates/urcl/README.md) names, not copied
here. A later commit of urcl may define the terms differently. Terms of this repo's own are
added below as they are resolved (`/mattpocock-skills:domain-modeling`). Where a term below
is also in urcl's glossary at that commit, as Command line is, the definition below is the
one this repo uses.

## Language

**Command line**:
A program and its Arguments, such as `snailbox inbox bob list`. It need not conform.
_Avoid_: command, argv, invocation

**Program**:
The token of a command line that names the program. It can be any token: empty, starting
with `-`, or not UTF-8. Prose writes it in lowercase, as urcl does; `Program` is its type.
_Avoid_: argv[0], executable, command name

**Arguments**:
The tokens of a command line after its program, such as `inbox bob list`. They can be any
tokens.
_Avoid_: argv, args, parameters, command line (for these tokens alone)

**A URCL**:
A command line that conforms: a program, a Path, an Action and Flags. `Urcl` is its type.
With the article it is one instance; "URCL" without one is the convention it conforms to.
_Avoid_: Parse, invocation, call

**Flag value**:
What one occurrence of a Flag has after its first `=`, such as `json` in `--format=json`. It
can be empty (`--format=`), which is not the same as no value (`--format`), and need not be
UTF-8. `FlagValue` is its type.
_Avoid_: argument, parameter, option value

**Error**:
Why a command line is not a URCL: the one rule of section 3.2 of the Specification it broke
and, unless there is no Action, the index among its Arguments of the token that broke it.
_Avoid_: failure, diagnostic
