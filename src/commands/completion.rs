use super::*;

const BASH_COMPLETION: &str = include_str!("../../completions/bash");
const ZSH_COMPLETION: &str = include_str!("../../completions/zsh");

pub const COMMAND: Command = builtin(
    "completion",
    "Output shell completion function",
    "usage: ppl completion <shell>",
    opts::none,
);

impl App {
    pub(super) fn completion(&self, args: &[String]) -> Result<bool> {
        let shell = args.first().ok_or_else(|| usage("No shell specified"))?;
        let script = match shell.as_str() {
            "bash" => BASH_COMPLETION,
            "zsh" => ZSH_COMPLETION,
            _ => return Err(Error::CompletionNotFound(shell.clone())),
        };
        print!("{script}");
        Ok(true)
    }
}
