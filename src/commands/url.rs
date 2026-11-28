use super::*;

pub const COMMAND: Command = builtin(
    "url",
    "List, show or change URLs",
    "usage: ppl url <contact> [<url>]",
    &[flag(Some('d'), "delete", "delete", true, "delete url")],
);

impl App {
    pub(super) fn url(&self, args: &[String], options: &Options) -> Result<bool> {
        self.attribute("url", args, options, |c| &mut c.urls)
    }
}
