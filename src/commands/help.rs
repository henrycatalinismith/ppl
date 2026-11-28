use super::*;

pub const COMMAND: Command = builtin(
    "help",
    "Show a list of commands",
    "Usage: ppl [options]",
    opts::none,
);

impl App {
    pub(super) fn help(&self) -> Result<bool> {
        let mut commands: Vec<&Command> = COMMANDS.iter().collect();
        commands.sort_by_key(|c| c.name);
        let width = commands.iter().map(|c| c.name.len()).max().unwrap_or(0);
        line("usage: ppl <command>");
        line("");
        for c in commands.iter().filter(|c| c.name != "help") {
            line(&format!("   {:width$}   {}", c.name, c.description));
        }
        line("");
        Ok(true)
    }
}
