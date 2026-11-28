use super::*;

pub const COMMAND: Command = builtin("shell", "Interactive mode", "usage: ppl shell", opts::none);

impl App {
    pub(super) fn shell(&self) -> Result<bool> {
        let tty = io::stdin().is_terminal();
        if tty {
            line(&format!("ppl {VERSION} (type \"exit\" to leave)"));
        }
        let prompt = if tty { "ppl> " } else { "" };
        let program = std::env::args().next().unwrap_or_else(|| "ppl".into());

        let mut editor =
            rustyline::DefaultEditor::new().map_err(|e| Error::Other(e.to_string()))?;
        let outcome = loop {
            match editor.readline(prompt) {
                Ok(input) => {
                    if input == "exit" {
                        break true;
                    }
                    let _ = editor.add_history_entry(input.as_str());
                    let _ = process::Command::new("/bin/sh")
                        .arg("-c")
                        .arg(format!("{program} {input}"))
                        .status();
                }
                Err(rustyline::error::ReadlineError::Interrupted) => break false,
                Err(_) => break true,
            }
        };
        if tty {
            line("");
        }
        Ok(outcome)
    }
}
