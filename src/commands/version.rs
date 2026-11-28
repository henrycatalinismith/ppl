use super::*;

pub const COMMAND: Command = builtin(
    "version",
    "Display ppl version information",
    "usage: ppl version",
    &[],
);

impl App {
    pub(super) fn version(&self) -> Result<bool> {
        line(&format!("ppl version {VERSION}"));
        Ok(true)
    }
}
