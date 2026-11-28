use super::*;

#[derive(Args)]
pub(super) struct MvOptions {
    #[arg(value_name = "contact")]
    pub(super) contact: String,
    #[arg(value_name = "new-id")]
    pub(super) new_id: String,
}

impl App {
    pub(super) fn mv(&self, options: &MvOptions) -> Result<bool> {
        let (old_id, new_id) = (&options.contact, &options.new_id);
        let storage = self.storage()?;
        let mut contact = storage.require_contact(old_id)?;
        if storage.load_contact(new_id)?.is_some() {
            error_line(&format!("There is already a contact with ID '{new_id}'"));
            return Ok(false);
        }
        storage.delete_contact(&contact)?;
        contact.id = new_id.clone();
        storage.save_contact(&contact)?;
        Ok(true)
    }
}
