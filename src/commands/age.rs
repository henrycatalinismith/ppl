use super::*;

#[derive(Args)]
pub(super) struct AgeOptions {
    #[arg(value_name = "contact")]
    pub(super) contact: Option<String>,
}

impl App {
    pub(super) fn age(&self, options: &AgeOptions) -> Result<bool> {
        let colors = self.colors("age");
        match &options.contact {
            None => {
                let book = self.storage()?.load_address_book()?;
                line(&format::address_book_ages(&book, &colors, self.today));
            }
            Some(id) => {
                let contact = self.storage()?.require_contact(id)?;
                line(&format::contact_age(&contact, &colors, self.today));
            }
        }
        Ok(true)
    }
}
