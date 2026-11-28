use super::*;

#[derive(Args)]
pub(super) struct ShowOptions {
    #[arg(value_name = "contact")]
    pub(super) contact: String,
}

impl App {
    pub(super) fn show(&self, options: &ShowOptions) -> Result<bool> {
        let id = &options.contact;
        let contact = self.storage()?.require_contact(id)?;
        line(&format::contact_full(&contact));
        Ok(true)
    }
}
