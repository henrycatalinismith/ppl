use super::*;

#[derive(Args)]
pub(super) struct BdayOptions {
    #[arg(value_name = "contact")]
    pub(super) contact: Option<String>,
    #[arg(value_name = "date")]
    pub(super) date: Option<String>,
}

impl App {
    pub(super) fn bday(&self, options: &BdayOptions) -> Result<bool> {
        let colors = self.colors("bday");
        match (&options.contact, &options.date) {
            (None, _) => {
                let book = self.storage()?.load_address_book()?;
                line(&format::address_book_birthdays(&book, &colors));
                Ok(true)
            }
            (Some(id), None) => {
                let contact = self.storage()?.require_contact(id)?;
                let birthday = format::contact_birthday(&contact, &colors);
                if birthday.is_empty() {
                    return Ok(false);
                }
                line(&birthday);
                Ok(true)
            }
            (Some(id), Some(date)) => {
                let mut contact = self.storage()?.require_contact(id)?;
                let birthday = dates::parse(date, self.today)
                    .ok_or_else(|| usage(&format!("Invalid date '{date}'")))?;
                contact.birthday = Some(birthday);
                self.storage()?.save_contact(&contact)?;
                Ok(true)
            }
        }
    }
}
