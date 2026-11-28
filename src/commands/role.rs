use super::*;

#[derive(Args)]
pub(super) struct RoleOptions {
    #[arg(value_name = "contact")]
    pub(super) contact: Option<String>,
    #[arg(value_name = "role")]
    pub(super) role: Option<String>,
    /// delete role
    #[arg(short, long)]
    delete: bool,
}

impl App {
    pub(super) fn role(&self, options: &RoleOptions) -> Result<bool> {
        self.attribute(
            "role",
            &options.contact,
            &options.role,
            options.delete,
            false,
            |c| &mut c.roles,
        )
    }
}
