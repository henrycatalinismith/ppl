use super::*;

#[derive(Args)]
pub(super) struct UrlOptions {
    #[arg(value_name = "contact")]
    pub(super) contact: Option<String>,
    #[arg(value_name = "url")]
    pub(super) url: Option<String>,
    /// delete url
    #[arg(short, long)]
    delete: bool,
}

impl App {
    pub(super) fn url(&self, options: &UrlOptions) -> Result<bool> {
        self.attribute(
            "url",
            &options.contact,
            &options.url,
            options.delete,
            false,
            |c| &mut c.urls,
        )
    }
}
