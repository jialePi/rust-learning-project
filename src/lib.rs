pub mod capstone;
pub mod fundamentals;
pub mod intermediate;
pub mod lessons;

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
