use super::*;

pub const COMMAND: Command = builtin(
    "nick",
    "List, show or change nicknames",
    "usage: ppl nick <contact> [<nickname>]",
    &[
        flag(Some('d'), "delete", "delete", true, "delete nickname"),
        flag(
            None,
            "no-color",
            "no_color",
            true,
            "turn off colored output",
        ),
    ],
);

impl App {
    pub(super) fn nick(&self, args: &[String], options: &Options) -> Result<bool> {
        self.attribute("nick", args, options, |c| &mut c.nicknames)
    }
}
