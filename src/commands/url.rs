use super::*;

pub const COMMAND: Command = builtin(
    "url",
    "List, show or change URLs",
    "usage: ppl url <contact> [<url>]",
    UrlOptions::augment_args,
);

#[derive(Args)]
pub(super) struct UrlOptions {
    /// delete url
    #[arg(short, long)]
    delete: bool,
}

impl App {
    pub(super) fn url(&self, args: &[String], options: &UrlOptions) -> Result<bool> {
        self.attribute("url", args, options.delete, false, |c| &mut c.urls)
    }
}
