use super::*;

pub const COMMAND: Command = builtin(
    "age",
    "List or show contacts's ages",
    "usage: ppl age",
    opts::none,
);

impl App {
    pub(super) fn age(&self, args: &[String]) -> Result<bool> {
        let colors = self.colors("age");
        match args.first() {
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
