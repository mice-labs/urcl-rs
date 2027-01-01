//! Tests of `urcl::parse`: tokens in, a Parse or an Error out.
//!
//! They cover every row of the two tables in section 3.4 of the Specification, the edge cases
//! of its section 3.1, and which Error is given when a command line breaks several rules.

use std::str;

use urcl::{Error, Parse, parse};

/// The tokens of a command line as section 3.4 writes it: split at each space.
fn tokens(command_line: &str) -> Vec<&[u8]> {
    command_line.split(' ').map(str::as_bytes).collect()
}

fn path<'a>(parse: &Parse<'a>) -> Vec<&'a [u8]> {
    parse
        .path()
        .segments()
        .iter()
        .map(|segment| segment.as_bytes())
        .collect()
}

#[track_caller]
fn assert_path_and_action(command_line: &str, segments: &[&str], action: &str) {
    let parse = parse(&tokens(command_line)).unwrap();

    let segments: Vec<&[u8]> = segments.iter().map(|segment| segment.as_bytes()).collect();
    assert_eq!(path(&parse), segments);
    assert_eq!(parse.action().as_str(), action);
}

#[track_caller]
fn assert_flags(command_line: &str, expected: &[(&str, &[Option<&str>])]) {
    let parse = parse(&tokens(command_line)).unwrap();

    let flags: Vec<(&str, Vec<Option<&str>>)> = parse
        .flags()
        .iter()
        .map(|flag| {
            let values = flag.occurrences().iter();
            let values = values.map(|value| value.map(|value| str::from_utf8(value).unwrap()));
            (flag.name(), values.collect())
        })
        .collect();
    let expected: Vec<(&str, Vec<Option<&str>>)> = expected
        .iter()
        .map(|&(name, values)| (name, values.to_vec()))
        .collect();
    assert_eq!(flags, expected);
}

#[test]
fn a_lone_action_has_an_empty_path() {
    assert_path_and_action("help", &[], "help");
    assert_path_and_action("version", &[], "version");
    assert_flags("help", &[]);
}

#[test]
fn the_last_positional_token_is_the_action_and_those_before_it_are_the_path() {
    assert_path_and_action("inbox help", &["inbox"], "help");
    assert_path_and_action(
        "inbox bob message 3f2a show",
        &["inbox", "bob", "message", "3f2a"],
        "show",
    );
    assert_path_and_action(
        "cloud aws sqs MyQueue describe",
        &["cloud", "aws", "sqs", "MyQueue"],
        "describe",
    );
    assert_path_and_action(
        "inbox list message show",
        &["inbox", "list", "message"],
        "show",
    );
}

#[test]
fn flags_follow_the_action() {
    let command_line = "inbox bob message list --state=unread --format=json";
    assert_path_and_action(command_line, &["inbox", "bob", "message"], "list");
    assert_flags(
        command_line,
        &[("state", &[Some("unread")]), ("format", &[Some("json")])],
    );
}

#[test]
fn a_repeated_flag_name_gives_one_flag_with_its_occurrences_in_order() {
    let command_line = "outbox alice message create --to=bob --to=carol --subject=hi --urgent";
    assert_path_and_action(command_line, &["outbox", "alice", "message"], "create");
    assert_flags(
        command_line,
        &[
            ("to", &[Some("bob"), Some("carol")]),
            ("subject", &[Some("hi")]),
            ("urgent", &[None]),
        ],
    );
}

#[test]
fn flags_are_in_order_of_first_appearance_when_their_occurrences_interleave() {
    assert_flags(
        "list --b=1 --a --b --a=2",
        &[("b", &[Some("1"), None]), ("a", &[None, Some("2")])],
    );
}

#[test]
fn an_empty_value_is_distinct_from_no_value() {
    assert_flags("list --x=", &[("x", &[Some("")])]);
    assert_flags("list --x", &[("x", &[None])]);
}

#[test]
fn a_value_is_everything_after_the_first_equals_sign() {
    assert_flags("list --x=a=b=", &[("x", &[Some("a=b=")])]);
}

#[test]
fn a_value_that_is_not_utf8_is_given_as_its_octets() {
    let tokens: [&[u8]; 2] = [b"list", b"--x=\xff"];
    let parse = parse(&tokens).unwrap();

    let occurrences = parse.flag("x").unwrap().occurrences();
    assert_eq!(occurrences, [Some(b"\xff".as_slice())]);
}

#[test]
fn a_flag_is_looked_up_by_its_exact_name() {
    let parse = parse(&tokens("list --to=bob --urgent")).unwrap();

    assert_eq!(parse.flag("urgent").unwrap().name(), "urgent");
    assert_eq!(parse.flag("t"), None);
    assert_eq!(parse.flag("--to"), None);
}

#[test]
fn a_segment_gives_its_text_only_when_it_is_utf8() {
    let tokens: [&[u8]; 3] = ["é".as_bytes(), b"\xff", b"show"];
    let parse = parse(&tokens).unwrap();

    let segments = parse.path().segments();
    assert_eq!(segments[0].to_str(), Some("é"));
    assert_eq!(segments[1].to_str(), None);
    assert_eq!(segments[1].as_bytes(), b"\xff");
}

#[track_caller]
fn assert_error(tokens: &[&[u8]], expected: Error) {
    assert_eq!(parse(tokens), Err(expected));
}

#[test]
fn a_command_line_with_no_positional_token_has_no_action() {
    assert_error(&[], Error::NoAction);
    assert_error(&tokens("--help"), Error::NoAction);
}

#[test]
fn the_last_positional_token_must_be_a_name() {
    assert_error(
        &tokens("inbox bob message List"),
        Error::ActionNotAName { index: 3 },
    );
    for not_a_name in ["3f2a", "lisT", "li_st", "li.st", "list=", "é"] {
        assert_error(
            &[b"inbox", not_a_name.as_bytes()],
            Error::ActionNotAName { index: 1 },
        );
    }
    assert_error(&[b"inbox", b"l\xff"], Error::ActionNotAName { index: 1 });
}

#[test]
fn a_name_can_hold_digits_and_dashes_after_its_first_letter() {
    assert_path_and_action("mark-read2-", &[], "mark-read2-");
    assert_flags("list --page-size2-=5", &[("page-size2-", &[Some("5")])]);
}

#[test]
fn an_empty_last_positional_token_is_an_action_that_is_not_a_name() {
    assert_error(&[b""], Error::ActionNotAName { index: 0 });
    assert_error(
        &[b"inbox", b"", b"--all"],
        Error::ActionNotAName { index: 1 },
    );
}

#[test]
fn a_segment_must_not_be_empty() {
    assert_error(&[b"inbox", b"", b"list"], Error::EmptySegment { index: 1 });
}

#[test]
fn every_token_after_the_action_must_be_a_flag() {
    assert_error(
        &tokens("inbox bob message list --state unread"),
        Error::NotAFlag { index: 5 },
    );
    assert_error(&tokens("inbox list -v"), Error::NotAFlag { index: 2 });
    assert_error(
        &tokens("inbox --format=json list"),
        Error::NotAFlag { index: 2 },
    );
    assert_error(
        &tokens("inbox bob message show -- 3f2a"),
        Error::NotAFlag { index: 4 },
    );
    for not_a_flag in ["-", "--=x", "--State", "--2", "---x", "--a_b", "--é"] {
        assert_error(
            &[b"list", not_a_flag.as_bytes()],
            Error::NotAFlag { index: 1 },
        );
    }
    assert_error(&[b"list", b"--all", b""], Error::NotAFlag { index: 2 });
}

#[test]
fn an_earlier_step_of_section_3_2_wins_over_a_lower_token_index() {
    assert_error(&[b"-v", b"", b"List"], Error::NoAction);
    assert_error(&[b"", b"List", b"-v"], Error::ActionNotAName { index: 1 });
    assert_error(
        &[b"inbox", b"", b"list", b"-v"],
        Error::EmptySegment { index: 1 },
    );
}

#[test]
fn the_lowest_token_index_wins_within_one_step() {
    assert_error(
        &[b"inbox", b"", b"", b"list"],
        Error::EmptySegment { index: 1 },
    );
    assert_error(
        &[b"list", b"--all", b"-v", b"unread"],
        Error::NotAFlag { index: 2 },
    );
}

#[track_caller]
fn assert_message(tokens: &[&[u8]], expected: &str) {
    let error: Box<dyn std::error::Error> = parse(tokens).unwrap_err().into();
    assert_eq!(error.to_string(), expected);
}

#[test]
fn an_error_reads_as_the_rule_broken_and_the_index_of_the_token() {
    assert_message(
        &[],
        "the command line has no Action: it must start with a token that does not start with `-`",
    );
    assert_message(
        &tokens("inbox List"),
        "the Action, the token at index 1, is not a name: a lowercase letter a-z, then any \
         number of lowercase letters, digits and `-`",
    );
    assert_message(
        &[b"inbox", b"", b"list"],
        "the Segment at token index 1 is empty",
    );
    assert_message(
        &tokens("list unread -v"),
        "the token at index 2 is not a Flag: `--` and a name, then optionally `=` and a value",
    );
}

#[test]
fn a_parse_outlives_the_list_of_tokens_it_was_found_from() {
    let command_line = String::from("inbox show");
    let parse = {
        let tokens = tokens(&command_line);
        parse(&tokens).unwrap()
    };

    assert_eq!(path(&parse), [b"inbox"]);
}
