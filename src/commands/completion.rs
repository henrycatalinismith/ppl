use super::*;

const BASH_COMPLETION: &str = include_str!("../../completions/bash");
const ZSH_COMPLETION: &str = include_str!("../../completions/zsh");

#[derive(Args)]
pub(super) struct CompletionOptions {
    #[arg(value_name = "shell")]
    shell: Shell,
}

#[derive(Clone, clap::ValueEnum)]
enum Shell {
    Bash,
    Zsh,
}

impl App {
    pub(super) fn completion(&self, options: &CompletionOptions) -> Result<bool> {
        print!(
            "{}",
            match options.shell {
                Shell::Bash => BASH_COMPLETION,
                Shell::Zsh => ZSH_COMPLETION,
            }
        );
        Ok(true)
    }
}
