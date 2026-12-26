use rust_learning_project::lessons::all_lessons;
use std::{fs, path::Path, process::Command};

fn navigate(args: &[&str]) -> String {
    let result = Command::new(env!("CARGO_BIN_EXE_rust_learning_project"))
        .args(args)
        .output()
        .unwrap();
    assert!(result.status.success(), "{args:?} {:?}", result.stderr);
    String::from_utf8(result.stdout).unwrap()
}

#[test]
fn every_chapter_leads_to_existing_material_in_both_languages() {
    let lessons = all_lessons();
    let roadmap = navigate(&[]);
    let list = navigate(&["list"]);
    let readme = include_str!("../README.md");
    assert_eq!(lessons.len(), 19);
    for (number, lesson) in lessons.iter().enumerate() {
        let id = lesson.id;
        assert_eq!(id, format!("{number:02}"));
        let summary = navigate(&["show", id]);
        let chapter = fs::read_to_string(lesson.document).unwrap();
        assert!(chapter.starts_with(&format!("# {id} ")));
        for title in [lesson.title, lesson.title_en] {
            assert!(summary.contains(title));
            assert!(list.contains(title));
        }
        assert!(roadmap.contains(lesson.document));
        assert!(summary.contains(lesson.document));
        assert!(readme.contains(&format!("]({})", lesson.document)));
        for suffix in ["exercises", "solutions"] {
            let path = format!("docs/{suffix}/{id}-{suffix}.md");
            let expected = (1..=16).contains(&number);
            assert_eq!(Path::new(&path).is_file(), expected, "{path}");
            assert_eq!(summary.contains(&path), expected, "{path}");
            assert_eq!(readme.contains(&format!("]({path})")), expected, "{path}");
        }
    }
}

#[test]
fn help_stage_and_chapter_shortcuts_work() {
    assert!(navigate(&["stage"]).contains("docs/30-day-plan.md"));
    assert!(navigate(&["--help"]).contains("cargo run -- show 03"));
    assert_eq!(navigate(&["show", "03"]), navigate(&["show", "3"]));
}

#[test]
fn chapter_commands_match_the_daily_practice_instructions() {
    let plan = include_str!("../docs/30-day-plan.md");
    for (chapter, command) in [
        ("02", "cargo run --example 01_basics -- 10"),
        ("03", "cargo run --example 02_ownership -- 学习"),
        (
            "06",
            "cargo run --example 04_error_handling -- bad-42 9 -24",
        ),
        ("08", "cargo test --doc chapter_08"),
        (
            "09",
            "cargo run --example 06_collections_iterators -- Rust rust",
        ),
        ("11", "cargo test --doc"),
        ("12", "cargo test --doc chapter_12"),
    ] {
        assert!(navigate(&["show", chapter]).contains(command));
        assert!(plan.contains(command));
    }
}

#[test]
fn invalid_chapter_ids_stay_on_one_diagnostic_line() {
    let output = Command::new(env!("CARGO_BIN_EXE_rust_learning_project"))
        .args(["show", "错\n\t\u{1b}[0m\u{2028}章"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    let message = String::from_utf8(output.stderr).unwrap();
    assert_eq!(message.lines().count(), 1);
    assert!(
        message.contains(r"错\n\t\u{1b}[0m\u{2028}章"),
        "{message:?}"
    );
}

#[test]
fn invalid_requests_return_an_actionable_error() {
    for args in [
        &["show"][..],
        &["show", "19"],
        &["show", ""],
        &["show", "3", "4"],
        &["show", "003"],
        &["stage", "bad"],
        &["typo"],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_rust_learning_project"))
            .args(args)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(!output.stderr.is_empty());
        assert!(output.stdout.is_empty());
    }
}

#[cfg(unix)]
#[test]
fn a_reader_can_stop_early_on_every_navigation_page() {
    use std::os::fd::OwnedFd;
    use std::os::unix::net::UnixStream;
    use std::process::Stdio;

    for args in [
        &[][..],
        &["list"],
        &["show", "03"],
        &["stage"],
        &["--help"],
        &["show", "19"],
    ] {
        let (writer, reader) = UnixStream::pair().unwrap();
        drop(reader);
        let output = Command::new(env!("CARGO_BIN_EXE_rust_learning_project"))
            .args(args)
            .stdout(Stdio::from(OwnedFd::from(writer)))
            .output()
            .unwrap();
        let invalid = args == ["show", "19"];
        assert_eq!(
            output.status.code(),
            Some(if invalid { 2 } else { 0 }),
            "{args:?} {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(output.stderr.is_empty(), !invalid);
    }
}

#[test]
fn chapter_diagnostics_have_matching_commands_and_compiler_examples() {
    for (id, chapter, diagnostic) in [
        ("08", include_str!("../docs/08-lifetimes.md"), "E0597"),
        ("12", include_str!("../docs/12-smart-pointers.md"), "E0277"),
    ] {
        let command = format!("cargo test --doc chapter_{id}");
        assert!(navigate(&["show", id]).contains(&command));
        assert!(chapter.contains(&command));
        assert!(chapter.contains(&format!("compile_fail,{diagnostic}")));
    }
}

#[test]
fn async_chapter_offers_the_wake_experiment() {
    let command = "cargo run --example 08_async_intro -- --wake";
    assert!(navigate(&["show", "14"]).contains(command));
    assert!(include_str!("../docs/14-async.md").contains(command));
}

#[test]
fn chapter_commands_point_to_real_examples_and_challenge_targets() {
    let manifest = include_str!("../exercises/Cargo.toml");
    let guide = include_str!("../exercises/README.md");
    for (chapter, example) in [
        ("02", "01_basics"),
        ("03", "02_ownership"),
        ("04", "03_structs_enums"),
        ("06", "04_error_handling"),
        ("07", "05_generics_traits"),
        ("10", "06_collections_iterators"),
        ("13", "07_concurrency"),
        ("14", "08_async_intro"),
    ] {
        assert!(navigate(&["show", chapter]).contains(&format!("cargo run --example {example}")));
        assert!(Path::new(&format!("examples/{example}.rs")).is_file());
    }
    for (chapter, level) in [
        ("02", 1),
        ("03", 2),
        ("06", 3),
        ("09", 4),
        ("10", 4),
        ("16", 5),
    ] {
        let target = format!("level_{level:02}");
        let command = format!("cargo test --manifest-path exercises/Cargo.toml --test {target}");
        assert!(navigate(&["show", chapter]).contains(&command));
        assert!(manifest.contains(&format!("name = \"{target}\"")));
        assert!(guide.contains(&command));
    }
}
