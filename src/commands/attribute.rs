use super::*;

impl App {
    pub(super) fn attribute(
        &self,
        command: &str,
        args: &[String],
        options: &Options,
        values: fn(&mut Contact) -> &mut Vec<String>,
    ) -> Result<bool> {
        let storage = self.storage()?;
        let mut colors = self.colors(command);
        match (args.first(), args.get(1)) {
            (None, _) => {
                if options.is_set("no_color") {
                    colors.clear();
                }
                let book = storage.load_address_book()?;
                line(&match command {
                    "nick" => format::address_book_nicknames(&book, &colors),
                    "org" => format::address_book_organizations(&book, &colors),
                    _ => format::address_book_urls(&book, &colors),
                });
            }
            (Some(id), None) => {
                let contact = storage.require_contact(id)?;
                line(&match command {
                    "nick" => format::contact_nicknames(&contact, &colors),
                    "org" => format::contact_organizations(&contact, &colors),
                    _ => format::contact_urls(&contact, &colors),
                });
            }
            (Some(id), Some(value)) => {
                let mut contact = storage.require_contact(id)?;
                let list = values(&mut contact);
                if options.is_set("delete") {
                    list.retain(|v| v != value);
                } else {
                    list.push(value.clone());
                }
                storage.save_contact(&contact)?;
            }
        }
        Ok(true)
    }
}
