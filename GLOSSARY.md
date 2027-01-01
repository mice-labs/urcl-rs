# Glossary

This repo implements [URCL](https://github.com/mice-labs/urcl), and uses its terms (Command
line, Conforming, Parse, Path, Segment, Action, Flag and the rest) as urcl's `GLOSSARY.md`
defines them at the commit that [the `urcl` crate's README](crates/urcl/README.md) names,
not copied here. A later commit of urcl may define them differently. Terms of this repo's
own are added below as they are resolved (`/mattpocock-skills:domain-modeling`).

## Language

**Error**:
Why a command line that is not conforming has no Parse: the one rule of section 3.2 of the
Specification it broke and, unless there is no Action, the index of the token that broke it.
_Avoid_: failure, diagnostic
