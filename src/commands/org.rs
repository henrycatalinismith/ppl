use super::*;

pub const COMMAND: Command = builtin(
    "org",
    "List, show or change organizations",
    "usage: ppl org <contact> [<organization>]",
    &[flag(
        Some('d'),
        "delete",
        "delete",
        true,
        "delete organization",
    )],
);

impl App {
    pub(super) fn org(&self, args: &[String], options: &Options) -> Result<bool> {
        self.attribute("org", args, options, |c| &mut c.organizations)
    }
}
