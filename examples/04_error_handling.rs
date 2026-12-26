use rust_learning_project::{TerminalText, cli_args, intermediate::half_of_even};

fn report(mut samples: Vec<String>) -> Vec<String> {
    if samples.is_empty() {
        samples = vec!["18".into(), "7".into(), "abc".into()];
    }

    let mut lines = Vec::new();
    for sample in samples {
        // Handle each error here so the next sample still gets a turn.
        let line = match half_of_even(&sample) {
            Ok(value) => format!("{} -> {value}", TerminalText(&sample)),
            Err(error) => format!("error: {}", TerminalText(&error)),
        };
        lines.push(line);
    }
    lines
}

fn main() -> Result<(), String> {
    let lines = report(cli_args()?);
    rust_learning_project::write_example(|out| {
        for line in lines {
            writeln!(out, "{line}")?;
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_arguments_keeps_the_three_demonstrations() {
        let lines = report(Vec::new());
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0], "18 -> 9");
        assert!(lines[1].contains("7 不是偶数"));
        assert!(lines[2].contains("无法解析 'abc'"));
    }

    #[test]
    fn each_sample_gets_one_line_even_with_pasted_control_characters() {
        let lines = report(vec!["\t18\n".into(), "错\r\u{1b}误".into()]);
        assert_eq!(lines[0], r"\t18\n -> 9");
        assert!(lines[1].contains(r"无法解析 '错\r\u{1b}误'"));
    }

    #[test]
    fn supplied_inputs_replace_the_defaults_and_errors_do_not_stop_the_loop() {
        let lines = report(vec!["bad-42".into(), "9".into(), "-24".into(), "0".into()]);
        assert_eq!(lines.len(), 4);
        assert!(lines[0].contains("无法解析 'bad-42'"));
        assert!(lines[1].contains("9 不是偶数"));
        assert_eq!(lines[2..], ["-24 -> -12", "0 -> 0"]);
    }
}
