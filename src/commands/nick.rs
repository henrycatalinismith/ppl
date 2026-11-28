use super::*;

#[derive(Args)]
pub(super) struct NickOptions {
    #[arg(value_name = "contact")]
    pub(super) contact: Option<String>,
    #[arg(value_name = "nickname")]
    pub(super) nickname: Option<String>,
    /// delete nickname
    #[arg(short, long)]
    delete: bool,
    /// turn off colored output
    #[arg(long)]
    no_color: bool,
}

impl App {
    pub(super) fn nick(&self, options: &NickOptions) -> Result<bool> {
        self.attribute(
            "nick",
            &options.contact,
            &options.nickname,
            options.delete,
            options.no_color,
            |c| &mut c.nicknames,
        )
    }
}
