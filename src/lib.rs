pub mod capstone;
pub mod fundamentals;
pub mod intermediate;
pub mod lessons;

use std::fmt::{self, Write as _};
use std::io;

/// Read the UTF-8 arguments expected by both teaching CLIs without panicking on OS strings.
pub fn cli_args() -> Result<Vec<String>, String> {
    std::env::args_os()
        .skip(1)
        .map(|arg| {
            arg.into_string()
                .map_err(|_| String::from("Arguments must be valid UTF-8 · 参数需使用 UTF-8 编码"))
        })
        .collect()
}

/// Write a teaching example to stdout. A reader such as `head` may close
/// the pipe early. Other write errors must still fail the example.
pub fn write_example(
    render: impl FnOnce(&mut dyn io::Write) -> io::Result<()>,
) -> Result<(), String> {
    match render(&mut io::stdout()) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        Err(error) => Err(format!("cannot write example output: {error}")),
    }
}

/// Display one user-supplied field without emitting control characters.
/// Borrow the original text so parsing, measurements and storage still use it.
///
/// ```
/// use rust_learning_project::TerminalText;
/// let title = "学习\u{8}Rust";
/// assert_eq!(TerminalText(title).to_string(), r"学习\u{8}Rust");
/// ```
pub struct TerminalText<'a>(pub &'a str);

impl fmt::Display for TerminalText<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for ch in self.0.chars() {
            if ch.is_control() || matches!(ch, '\u{2028}' | '\u{2029}') {
                write!(f, "{}", ch.escape_default())?;
            } else {
                f.write_char(ch)?;
            }
        }
        Ok(())
    }
}

// Compile the bilingual chapters as doctests without embedding them in normal builds.
#[cfg(doctest)]
mod chapters {
    #[doc = include_str!("../docs/00-roadmap.md")]
    mod chapter_00 {}
    #[doc = include_str!("../docs/01-environment.md")]
    mod chapter_01 {}
    #[doc = include_str!("../docs/02-basics.md")]
    mod chapter_02 {}
    #[doc = include_str!("../docs/03-ownership.md")]
    mod chapter_03 {}
    #[doc = include_str!("../docs/04-structs-enums-match.md")]
    mod chapter_04 {}
    #[doc = include_str!("../docs/05-modules-crates.md")]
    mod chapter_05 {}
    #[doc = include_str!("../docs/06-error-handling.md")]
    mod chapter_06 {}
    #[doc = include_str!("../docs/07-generics-traits.md")]
    mod chapter_07 {}
    #[doc = include_str!("../docs/08-lifetimes.md")]
    mod chapter_08 {}
    #[doc = include_str!("../docs/09-collections.md")]
    mod chapter_09 {}
    #[doc = include_str!("../docs/10-iterators-closures.md")]
    mod chapter_10 {}
    #[doc = include_str!("../docs/11-testing-tooling.md")]
    mod chapter_11 {}
    #[doc = include_str!("../docs/12-smart-pointers.md")]
    mod chapter_12 {}
    #[doc = include_str!("../docs/13-concurrency.md")]
    mod chapter_13 {}
    #[doc = include_str!("../docs/14-async.md")]
    mod chapter_14 {}
    #[doc = include_str!("../docs/15-ecosystem.md")]
    mod chapter_15 {}
    #[doc = include_str!("../docs/16-capstone.md")]
    mod chapter_16 {}
    #[doc = include_str!("../docs/17-rust-terminology.md")]
    mod chapter_17 {}
    #[doc = include_str!("../docs/18-common-compiler-errors.md")]
    mod chapter_18 {}
}
