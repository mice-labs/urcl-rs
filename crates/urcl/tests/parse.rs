//! Tests of `urcl::CommandLine::parse`: a program and Arguments in, a Urcl or an Error out.
//!
//! They cover every row of the two tables in section 3.4 of the Specification and of the table
//! in its section 3.5, the edge cases of its section 3.1, a program that is any token, the text
//! of a program, a Segment and a Flag value, which programs, Paths, Segments, Actions, Flags and
//! Flag values are equal, and which Error is given when a command line breaks several rules.

use std::fmt::Debug;

use urcl::{CommandLine, Error, Flag, FlagValue, Path};

/// Arguments as sections 3.4 and 3.5 write them: split at each space.
fn split_at_spaces(arguments: &str) -> Vec<&[u8]> {
    arguments.split(' ').map(str::as_bytes).collect()
}

fn snailbox(arguments: &[&[u8]]) -> CommandLine {
    CommandLine::new("snailbox", arguments.iter().copied())
}

fn path_octets<'a>(path: &Path<'a>) -> Vec<&'a [u8]> {
    path.segments()
        .iter()
        .map(|segment| segment.as_bytes())
        .collect()
}

#[test]
fn a_urcl_gives_its_program_as_the_token_given_whatever_that_token_is() {
    let programs: [&[u8]; 6] = [b"snailbox", b"./Snail box", b"", b"-v", b"--all=x", b"\xff"];
    for program in programs {
        let command_line = CommandLine::new(program, ["inbox", "list", "--all"]);
        let urcl = command_line.parse().unwrap();

        assert_eq!(urcl.program().as_bytes(), program);
        assert_eq!(path_octets(urcl.path()), [b"inbox"]);
        assert_eq!(urcl.action().as_str(), "list");
        assert_eq!(urcl.flags().len(), 1);
    }
}

#[track_caller]
fn assert_path(path: &Path, expected: &[&str]) {
    let expected: Vec<&[u8]> = expected.iter().map(|segment| segment.as_bytes()).collect();
    assert_eq!(path_octets(path), expected);
}

#[track_caller]
fn assert_path_and_action(arguments: &str, path: &[&str], action: &str) {
    let command_line = snailbox(&split_at_spaces(arguments));
    let urcl = command_line.parse().unwrap();

    assert_path(urcl.path(), path);
    assert_eq!(urcl.action().as_str(), action);
}

#[track_caller]
fn assert_flags(arguments: &str, expected: &[(&str, &[Option<&str>])]) {
    let command_line = snailbox(&split_at_spaces(arguments));
    let urcl = command_line.parse().unwrap();

    let flags: Vec<(&str, Vec<Option<&str>>)> = urcl
        .flags()
        .iter()
        .map(|flag| {
            let values = flag.occurrences().iter();
            let values = values.map(|value| value.map(|value| value.to_str().unwrap()));
            (flag.name(), values.collect())
        })
        .collect();
    let expected: Vec<(&str, Vec<Option<&str>>)> = expected
        .iter()
        .map(|&(name, values)| (name, values.to_vec()))
        .collect();
    assert_eq!(flags, expected);
}

#[track_caller]
fn assert_parse(arguments: &str, path: &[&str], action: &str, flags: &[(&str, &[Option<&str>])]) {
    assert_path_and_action(arguments, path, action);
    assert_flags(arguments, flags);
}

#[test]
fn each_conforming_example_of_section_3_4_has_the_path_action_and_flags_of_its_row() {
    assert_parse("help", &[], "help", &[]);
    assert_parse("version", &[], "version", &[]);
    assert_parse("inbox help", &["inbox"], "help", &[]);
    assert_parse(
        "inbox bob message list --state=unread --format=json",
        &["inbox", "bob", "message"],
        "list",
        &[("state", &[Some("unread")]), ("format", &[Some("json")])],
    );
    assert_parse(
        "inbox bob message 3f2a show",
        &["inbox", "bob", "message", "3f2a"],
        "show",
        &[],
    );
    assert_parse(
        "outbox alice message create --to=bob --to=carol --subject=hi --urgent",
        &["outbox", "alice", "message"],
        "create",
        &[
            ("to", &[Some("bob"), Some("carol")]),
            ("subject", &[Some("hi")]),
            ("urgent", &[None]),
        ],
    );
    assert_parse(
        "cloud aws sqs MyQueue describe",
        &["cloud", "aws", "sqs", "MyQueue"],
        "describe",
        &[],
    );
    assert_parse(
        "inbox list message show",
        &["inbox", "list", "message"],
        "show",
        &[],
    );
}

#[track_caller]
fn assert_full_path_and_action(row: &str, program: &str, path: &[&str], action: &str) {
    let (given_program, arguments) = row.split_once(' ').unwrap();
    let command_line = CommandLine::new(given_program, split_at_spaces(arguments));
    let urcl = command_line.parse().unwrap();

    let full_path = urcl.full_path();
    assert_eq!(full_path.program().to_str(), Ok(program));
    assert_path(full_path.path(), path);
    assert_eq!(urcl.action().as_str(), action);
}

#[test]
fn each_example_of_section_3_5_has_the_full_path_and_action_of_its_row() {
    assert_full_path_and_action("snailbox version", "snailbox", &[], "version");
    assert_full_path_and_action(
        "snailbox inbox bob message list",
        "snailbox",
        &["inbox", "bob", "message"],
        "list",
    );
    assert_full_path_and_action(
        "snailbox inbox bob message list --state=unread",
        "snailbox",
        &["inbox", "bob", "message"],
        "list",
    );
}

#[test]
fn a_lone_action_has_an_empty_path() {
    assert_path_and_action("list", &[], "list");
}

#[test]
fn a_repeated_flag_name_gives_one_flag_with_its_occurrences_in_order() {
    assert_flags(
        "list --to=bob --to=carol",
        &[("to", &[Some("bob"), Some("carol")])],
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
fn the_values_of_a_flag_leave_out_only_the_occurrences_with_no_value() {
    let command_line = snailbox(&split_at_spaces("list --x=a --x --x= --x=b --y"));
    let urcl = command_line.parse().unwrap();

    let values = urcl.flag("x").unwrap().values();
    let values: Vec<&str> = values.map(|value| value.to_str().unwrap()).collect();
    assert_eq!(values, ["a", "", "b"]);
    assert_eq!(urcl.flag("y").unwrap().values().count(), 0);
}

#[test]
fn a_value_is_everything_after_the_first_equals_sign() {
    assert_flags("list --x=a=b=", &[("x", &[Some("a=b=")])]);
}

#[test]
fn a_flag_value_gives_its_text_or_an_error_when_it_is_not_utf8() {
    let command_line = snailbox(&[b"list", "--x=é".as_bytes(), b"--x=a\xff"]);
    let urcl = command_line.parse().unwrap();

    let values: Vec<FlagValue> = urcl.flag("x").unwrap().values().collect();
    assert_eq!(values[0].to_str(), Ok("é"));
    assert_eq!(values[1].to_str().unwrap_err().valid_up_to(), 1);
    assert_eq!(values[1].as_bytes(), b"a\xff");
}

#[test]
fn a_flag_is_looked_up_by_its_exact_name() {
    let command_line = snailbox(&split_at_spaces("list --to=bob --urgent"));
    let urcl = command_line.parse().unwrap();

    assert_eq!(urcl.flag("urgent").unwrap().name(), "urgent");
    assert!(urcl.flag("t").is_none());
    assert!(urcl.flag("--to").is_none());
}

#[test]
fn a_program_gives_its_text_or_an_error_when_it_is_not_utf8() {
    let command_line = CommandLine::new("é", ["show"]);
    let urcl = command_line.parse().unwrap();
    assert_eq!(urcl.program().to_str(), Ok("é"));

    let command_line = CommandLine::new(b"a\xff", ["show"]);
    let urcl = command_line.parse().unwrap();
    assert_eq!(urcl.program().to_str().unwrap_err().valid_up_to(), 1);
}

#[test]
fn a_segment_gives_its_text_or_an_error_when_it_is_not_utf8() {
    let command_line = snailbox(&["é".as_bytes(), b"a\xff", b"show"]);
    let urcl = command_line.parse().unwrap();

    let segments = urcl.path().segments();
    assert_eq!(segments[0].to_str(), Ok("é"));
    assert_eq!(segments[1].to_str().unwrap_err().valid_up_to(), 1);
    assert_eq!(segments[1].as_bytes(), b"a\xff");
}

#[track_caller]
fn assert_equals_only_same<T: Eq + Debug>(given: &T, same: &T, different: &[T]) {
    assert_eq!(given, same);
    for other in different {
        assert_ne!(given, other);
    }
}

#[test]
fn programs_are_equal_when_their_octets_are() {
    let programs: [&[u8]; 5] = [b"a\xff", b"a\xff", b"a\xfe", b"A\xff", b"./a\xff"];
    let command_lines = programs.map(|program| CommandLine::new(program, ["list"]));
    let [given, same, different @ ..] = command_lines
        .each_ref()
        .map(|command_line| command_line.parse().unwrap().program());

    assert_equals_only_same(&given, &same, &different);
}

#[test]
fn segments_are_equal_when_their_octets_are() {
    let command_line = snailbox(&[b"a\xff", b"a\xff", b"a\xfe", b"A\xff", b"a", b"show"]);
    let urcl = command_line.parse().unwrap();
    let [given, same, different @ ..] = urcl.path().segments() else {
        panic!("the Path has fewer than two Segments");
    };

    assert_equals_only_same(given, same, different);
}

#[test]
fn actions_are_equal_when_their_octets_are() {
    let command_lines =
        ["list", "list", "lists", "show"].map(|action| CommandLine::new("snailbox", [action]));
    let [given, same, different @ ..] = command_lines
        .each_ref()
        .map(|command_line| command_line.parse().unwrap().action());

    assert_equals_only_same(&given, &same, &different);
}

#[test]
fn flag_values_are_equal_when_their_octets_are_whatever_their_flag() {
    let command_line = snailbox(&[
        b"list",
        b"--x=a\xff",
        b"--y=a\xff",
        b"--y=a\xfe",
        b"--y=A\xff",
        b"--y=",
    ]);
    let urcl = command_line.parse().unwrap();
    let given = urcl.flag("x").unwrap().values().next().unwrap();
    let values: Vec<FlagValue> = urcl.flag("y").unwrap().values().collect();

    assert_equals_only_same(&given, &values[0], &values[1..]);
}

#[test]
fn paths_are_equal_when_their_segments_are_in_order() {
    let command_lines = [
        "inbox bob show",
        "inbox bob list --all",
        "bob inbox show",
        "inbox show",
        "inbox bob message show",
        "inbox Bob show",
        "show",
    ]
    .map(|arguments| snailbox(&split_at_spaces(arguments)));
    let [given, same, different @ ..] = command_lines
        .each_ref()
        .map(|command_line| command_line.parse().unwrap().path().clone());

    assert_equals_only_same(&given, &same, &different);
}

#[track_caller]
fn assert_flag_x_equals_only_same(given: &str, same: &str, different: &[&str]) {
    let command_lines: Vec<CommandLine> = [given, same]
        .iter()
        .chain(different)
        .map(|arguments| snailbox(&split_at_spaces(arguments)))
        .collect();
    let flags: Vec<Flag> = command_lines
        .iter()
        .map(|command_line| command_line.parse().unwrap().flag("x").unwrap().clone())
        .collect();

    assert_equals_only_same(&flags[0], &flags[1], &flags[2..]);
}

#[test]
fn flags_are_equal_when_their_occurrences_are_in_order() {
    assert_flag_x_equals_only_same(
        "list --x=a --x --x=b",
        "show --x=a --y --x --x=b",
        &[
            "list --x=b --x --x=a",
            "list --x=a --x=b",
            "list --x=a --x= --x=b",
            "list --x=a --x --x=B",
        ],
    );
}

#[test]
fn a_flag_with_no_value_is_not_equal_to_one_with_an_empty_value() {
    assert_flag_x_equals_only_same("list --x", "list --x", &["list --x="]);
    assert_flag_x_equals_only_same("list --x=", "list --x=", &["list --x"]);
}

#[test]
fn flags_with_different_names_are_not_equal() {
    let command_line = snailbox(&split_at_spaces("list --x=a --y=a"));
    let urcl = command_line.parse().unwrap();

    assert_ne!(urcl.flag("x"), urcl.flag("y"));
}

#[track_caller]
fn assert_error(arguments: &[&[u8]], expected: Error) {
    assert_eq!(snailbox(arguments).parse().unwrap_err(), expected);
}

#[test]
fn a_command_line_with_no_positional_token_has_no_action() {
    assert_error(&[], Error::NoAction);
    assert_error(&split_at_spaces("--help"), Error::NoAction);
}

#[test]
fn the_last_positional_token_must_be_a_name() {
    assert_error(
        &split_at_spaces("inbox bob message List"),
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
        &split_at_spaces("inbox bob message list --state unread"),
        Error::NotAFlag { index: 5 },
    );
    assert_error(
        &split_at_spaces("inbox list -v"),
        Error::NotAFlag { index: 2 },
    );
    assert_error(
        &split_at_spaces("inbox --format=json list"),
        Error::NotAFlag { index: 2 },
    );
    assert_error(
        &split_at_spaces("inbox bob message show -- 3f2a"),
        Error::NotAFlag { index: 4 },
    );
    for not_a_flag in ["-", "-ab", "--=x", "--State", "--2", "---x", "--a_b", "--é"] {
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

#[test]
fn a_command_line_outlives_the_tokens_it_was_made_from() {
    let command_line = {
        let program = String::from("snailbox");
        let arguments = String::from("inbox show");
        CommandLine::new(program.as_bytes(), split_at_spaces(&arguments))
    };
    let urcl = command_line.parse().unwrap();

    assert_eq!(urcl.program().as_bytes(), b"snailbox");
    assert_eq!(path_octets(urcl.path()), [b"inbox"]);
}

#[test]
fn what_a_urcl_gives_outlives_it_and_borrows_from_the_command_line() {
    let command_line = snailbox(&split_at_spaces("inbox show"));
    let (program, path) = {
        let urcl = command_line.parse().unwrap();
        (urcl.program(), path_octets(urcl.path()))
    };

    assert_eq!(program.as_bytes(), b"snailbox");
    assert_eq!(path, [b"inbox"]);
}
