use super::*;

pub const COMMAND: Command = builtin(
    "nick",
    "List, show or change nicknames",
    "usage: ppl nick <contact> [<nickname>]",
    NickOptions::augment_args,
);

#[derive(Args)]
pub(super) struct NickOptions {
    /// delete nickname
    #[arg(short, long)]
    delete: bool,
    /// turn off colored output
    #[arg(long)]
    no_color: bool,
}

impl App {
    pub(super) fn nick(&self, args: &[String], options: &NickOptions) -> Result<bool> {
        self.attribute("nick", args, options.delete, options.no_color, |c| {
            &mut c.nicknames
        })
    }
}
