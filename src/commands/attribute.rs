use super::*;

impl App {
    pub(super) fn attribute(
        &self,
        command: &str,
        contact: &Option<String>,
        value: &Option<String>,
        delete: bool,
        no_color: bool,
        values: fn(&mut Contact) -> &mut Vec<String>,
    ) -> Result<bool> {
        let storage = self.storage()?;
        let mut colors = self.colors(command);
        match (contact, value) {
            (None, _) => {
                if no_color {
                    colors.clear();
                }
                let book = storage.load_address_book()?;
                line(&match command {
                    "nick" => format::address_book_nicknames(&book, &colors),
                    "cat" => format::address_book_categories(&book, &colors),
                    "org" => format::address_book_organizations(&book, &colors),
                    "role" => format::address_book_roles(&book, &colors),
                    "title" => format::address_book_titles(&book, &colors),
                    _ => format::address_book_urls(&book, &colors),
                });
            }
            (Some(id), None) => {
                let contact = storage.require_contact(id)?;
                line(&match command {
                    "nick" => format::contact_nicknames(&contact, &colors),
                    "cat" => format::contact_categories(&contact, &colors),
                    "org" => format::contact_organizations(&contact, &colors),
                    "role" => format::contact_roles(&contact, &colors),
                    "title" => format::contact_titles(&contact, &colors),
                    _ => format::contact_urls(&contact, &colors),
                });
            }
            (Some(id), Some(value)) => {
                let mut contact = storage.require_contact(id)?;
                let list = values(&mut contact);
                if delete {
                    list.retain(|v| v != value);
                } else if !(command == "cat" && list.contains(value)) {
                    list.push(value.clone());
                }
                storage.save_contact(&contact)?;
            }
        }
        Ok(true)
    }
}
