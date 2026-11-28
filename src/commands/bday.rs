use super::*;

pub const COMMAND: Command = builtin(
    "bday",
    "List, show or change birthdays",
    "usage: ppl birthday <contact> [<date>]",
    opts::none,
);

impl App {
    pub(super) fn bday(&self, args: &[String]) -> Result<bool> {
        let colors = self.colors("bday");
        match (args.first(), args.get(1)) {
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
