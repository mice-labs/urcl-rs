# Glossary

This repo implements [URCL](https://github.com/mice-labs/urcl), and uses its terms
(Conforming, Path, Segment, Action, Flag and the rest) as urcl's `GLOSSARY.md` defines them
at the commit that [the `urcl` crate's README](crates/urcl/README.md) names, not copied
here. Command line, Arguments and a URCL are the exceptions: that README defines them. A
later commit of urcl may define the terms differently. Terms of this repo's own are added
below as they are resolved (`/mattpocock-skills:domain-modeling`).

## Language

**Error**:
Why a command line is not a URCL: the one rule of section 3.2 of the Specification it broke
and, unless there is no Action, the index among its Arguments of the token that broke it.
_Avoid_: failure, diagnostic
