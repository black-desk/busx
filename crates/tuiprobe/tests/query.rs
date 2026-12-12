// SPDX-FileCopyrightText: 2026 Chen Linxuan <me@black-desk.cn>
//
// SPDX-License-Identifier: MIT

use portable_pty::CommandBuilder;
use tuiprobe::{KeyCode, Regex, Screen, Style, TuiProbe};

#[test]
fn styles_follow_current_cells_after_cursor_moves_and_erases() {
    let mut screen = Screen::new(40, 5);
    // SGR state survives a cursor move and separate output writes.
    screen.feed(b"\x1b[7mWrite\x1b[3;12H");
    screen.feed(b"Read\x1b[0m\x1b[5;1HRead");
    screen.find_text("Read").assert_count(2);
    screen
        .find_text("Read")
        .with_style(Style::Inverse)
        .assert_count(1);
    screen
        .find_text("Read")
        .without_style(Style::Inverse)
        .assert_count(1);

    // Replace the selected text, then clear the screen: old ANSI output
    // must never contribute matches to the current visible screen.
    screen.feed(b"\x1b[3;12HRead");
    screen
        .find_text("Read")
        .with_style(Style::Inverse)
        .assert_count(0);
    screen.feed(b"\x1b[2J");
    screen.find_text("Read").assert_count(0);
}

#[test]
fn every_matched_cell_must_satisfy_each_requested_style() {
    let mut screen = Screen::new(40, 5);
    screen.feed(b"\x1b[7mR\x1b[0mead\r\n\x1b[1;7mRead\x1b[0m\r\n\x1b[7mRead\x1b[0m");
    screen.find_text("Read").assert_count(3);
    screen
        .find_text("Read")
        .with_style(Style::Inverse)
        .assert_count(2);
    screen
        .find_text("Read")
        .with_style(Style::Inverse)
        .with_style(Style::Bold)
        .assert_count(1);
    screen
        .find_text("Read")
        .with_style(Style::Inverse)
        .without_style(Style::Bold)
        .assert_count(1);
    // Mixed normal/reversed text is neither wholly reversed nor wholly normal.
    screen
        .find_text("Read")
        .without_style(Style::Inverse)
        .assert_count(0);
}

#[test]
fn regex_matches_values_with_their_labels_without_fixing_spacing_or_position() {
    let current = Regex::new(r"(?m)Current[ \t]+0[ \t]*$").unwrap();
    let mut screen = Screen::new(40, 6);
    screen.feed(b"Current  0.5\r\nNew value  0\r\n");
    screen.find_regex(&current).assert_count(0);
    screen.feed(b"\x1b[5;7HCurrent     0");
    screen.find_regex(&current).assert_count(1);
    screen.feed(b"\x1b[6;1HCurrent 0");
    screen.find_regex(&current).assert_count(2);

    // Literal metacharacters are never interpreted as regex syntax.
    screen.feed(b"\x1b[2J\x1b[Horg.busx.Test [a]+\r\norgXbusxXTest aaaa");
    screen.find_text("org.busx.Test [a]+").assert_count(1);
    screen.find_text("").assert_count(0);
    screen
        .find_regex(&Regex::new(r"^|$").unwrap())
        .assert_count(0);
}

#[test]
fn unicode_queries_map_styles_to_cells_instead_of_utf8_offsets() {
    let mut screen = Screen::new(40, 5);
    screen.feed("前缀 \x1b[1;7m👁 Read e\u{301}\x1b[0m\r\n普通 Read".as_bytes());
    screen
        .find_text("👁 Read e\u{301}")
        .with_style(Style::Inverse)
        .with_style(Style::Bold)
        .assert_count(1);
    screen.find_text("Read").assert_count(2);
    screen
        .find_regex(&Regex::new(r"Read e\x{301}").unwrap())
        .with_style(Style::Inverse)
        .assert_count(1);
    screen
        .find_text("普通 Read")
        .without_style(Style::Inverse)
        .assert_count(1);
}

#[test]
fn regex_row_separators_do_not_join_unrelated_labels_and_values() {
    let mut screen = Screen::new(40, 5);
    screen.feed(b"Current\r\n0.5\r\n\x1b[7mRead\r\nWatch\x1b[0m");
    screen
        .find_regex(&Regex::new(r"Current[ \t]+0\.5").unwrap())
        .assert_count(0);
    screen
        .find_regex(&Regex::new(r"Read\nWatch").unwrap())
        .with_style(Style::Inverse)
        .assert_count(1);
}

#[test]
fn count_failure_reports_pattern_styles_and_unfiltered_matches() {
    let mut screen = Screen::new(40, 5);
    screen.feed(b"Read");
    let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        screen
            .find_text("Read")
            .with_style(Style::Inverse)
            .assert_count(1);
    }))
    .unwrap_err();
    let message = failure.downcast_ref::<String>().unwrap();
    assert!(message.contains("Read"), "{message}");
    assert!(message.contains("Inverse"), "{message}");
    assert!(
        message.contains("1 text matches before style filtering"),
        "{message}"
    );
}

#[test]
fn style_wait_observes_new_output_even_when_text_does_not_change() {
    let mut probe = TuiProbe::new(40, 5).unwrap();
    let mut cmd = CommandBuilder::new("sh");
    cmd.args([
        "-c",
        r"stty -echo; printf 'Read'; read -r reply; printf '\033[1;1H\033[7mRead\033[0m'",
    ]);
    probe.spawn(cmd).unwrap();
    probe.wait_for(|text| text.contains("Read")).unwrap();
    probe
        .screen()
        .find_text("Read")
        .with_style(Style::Inverse)
        .assert_count(0);
    probe.send_key(KeyCode::Enter).unwrap();
    probe
        .wait_for_screen(|screen| screen.find_text("Read").with_style(Style::Inverse).count() == 1)
        .unwrap();
    probe.screen().find_text("Read").assert_count(1);
}
