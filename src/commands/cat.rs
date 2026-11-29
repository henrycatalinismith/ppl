use super::*;

#[derive(Args)]
pub(super) struct CatOptions {
    #[arg(value_name = "contact")]
    pub(super) contact: Option<String>,
    #[arg(value_name = "category")]
    pub(super) category: Option<String>,
    /// delete category
    #[arg(short, long)]
    delete: bool,
    /// turn off colored output
    #[arg(long)]
    no_color: bool,
}

impl App {
    pub(super) fn cat(&self, options: &CatOptions) -> Result<bool> {
        self.attribute(
            "cat",
            &options.contact,
            &options.category,
            options.delete,
            options.no_color,
            |c| &mut c.categories,
        )
    }
}
