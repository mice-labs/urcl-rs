//! Tests of how an `urcl::Error` reads, for each Error that `urcl::parse` gives.

use urcl::parse;

#[track_caller]
fn assert_message(tokens: &[&[u8]], expected: &str) {
    let error: Box<dyn std::error::Error> = parse(tokens).unwrap_err().into();
    assert_eq!(error.to_string(), expected);
}

#[test]
fn an_error_reads_as_the_rule_broken_and_the_index_of_any_token_at_fault() {
    assert_message(
        &[],
        "the command line has no Action: it must start with a token that does not start with `-`",
    );
    assert_message(
        &[b"inbox", b"List"],
        "the Action, the token at index 1, is not a name: a lowercase letter a-z, then any \
         number of lowercase letters, digits and `-`",
    );
    assert_message(
        &[b"inbox", b"", b"list"],
        "the Segment at token index 1 is empty",
    );
    assert_message(
        &[b"list", b"unread", b"-v"],
        "the token at index 2 is not a Flag: `--` and a name, then optionally `=` and a value",
    );
}
