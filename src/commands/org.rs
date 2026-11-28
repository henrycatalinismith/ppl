use super::*;

pub const COMMAND: Command = builtin(
    "org",
    "List, show or change organizations",
    "usage: ppl org <contact> [<organization>]",
    OrgOptions::augment_args,
);

#[derive(Args)]
pub(super) struct OrgOptions {
    /// delete organization
    #[arg(short, long)]
    delete: bool,
}

impl App {
    pub(super) fn org(&self, args: &[String], options: &OrgOptions) -> Result<bool> {
        self.attribute("org", args, options.delete, false, |c| &mut c.organizations)
    }
}
