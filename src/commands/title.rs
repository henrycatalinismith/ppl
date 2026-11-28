use super::*;

#[derive(Args)]
pub(super) struct TitleOptions {
    #[arg(value_name = "contact")]
    pub(super) contact: Option<String>,
    #[arg(value_name = "title")]
    pub(super) title: Option<String>,
    /// delete job title
    #[arg(short, long)]
    delete: bool,
}

impl App {
    pub(super) fn title(&self, options: &TitleOptions) -> Result<bool> {
        self.attribute(
            "title",
            &options.contact,
            &options.title,
            options.delete,
            false,
            |c| &mut c.titles,
        )
    }
}
