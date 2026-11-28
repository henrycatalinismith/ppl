use super::*;

#[derive(Args)]
pub(super) struct OrgOptions {
    #[arg(value_name = "contact")]
    pub(super) contact: Option<String>,
    #[arg(value_name = "organization")]
    pub(super) organization: Option<String>,
    /// delete organization
    #[arg(short, long)]
    delete: bool,
}

impl App {
    pub(super) fn org(&self, options: &OrgOptions) -> Result<bool> {
        self.attribute(
            "org",
            &options.contact,
            &options.organization,
            options.delete,
            false,
            |c| &mut c.organizations,
        )
    }
}
