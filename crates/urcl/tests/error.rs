//! Tests of how an `urcl::Error` reads, for each Error that `urcl::CommandLine::parse` gives.

use urcl::CommandLine;

#[track_caller]
fn assert_message(arguments: &[&str], expected: &str) {
    let command_line = CommandLine::new("snailbox", arguments.iter().copied());
    let error: Box<dyn std::error::Error> = command_line.parse().unwrap_err().into();
    assert_eq!(error.to_string(), expected);
}

#[test]
fn an_error_reads_as_the_rule_broken_and_the_index_of_any_token_at_fault() {
    assert_message(
        &[],
        "the command line has no Action: its Arguments must start with a token that does not \
         start with `-`",
    );
    assert_message(
        &["inbox", "List"],
        "the Action, the token at index 1 of the Arguments, is not a name: a lowercase letter \
         a-z, then any number of lowercase letters, digits and `-`",
    );
    assert_message(
        &["inbox", "", "list"],
        "the Segment at index 1 of the Arguments is empty",
    );
    assert_message(
        &["list", "unread", "-v"],
        "the token at index 2 of the Arguments is not a Flag: `--` and a name, then optionally \
         `=` and a value",
    );
}
