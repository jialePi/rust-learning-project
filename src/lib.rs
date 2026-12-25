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
