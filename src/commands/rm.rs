use super::*;

#[derive(Args)]
pub(super) struct RmOptions {
    #[arg(value_name = "contact")]
    pub(super) contact: String,
}

impl App {
    pub(super) fn rm(&self, options: &RmOptions) -> Result<bool> {
        let id = &options.contact;
        let storage = self.storage()?;
        let contact = storage.require_contact(id)?;
        storage.delete_contact(&contact)?;
        Ok(true)
    }
}
