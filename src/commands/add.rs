use super::*;

#[derive(Args)]
pub(super) struct AddOptions {
    #[arg(value_name = "contact")]
    pub(super) contact: String,
    #[arg(value_name = "name")]
    pub(super) name: String,
}

impl App {
    pub(super) fn add(&self, options: &AddOptions) -> Result<bool> {
        let contact = Contact {
            id: options.contact.clone(),
            name: Name::parse(&options.name),
            ..Contact::default()
        };
        self.storage()?.save_contact(&contact)?;
        Ok(true)
    }
}
