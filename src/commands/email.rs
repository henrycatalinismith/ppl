use super::*;

pub const COMMAND: Command = builtin(
    "email",
    "Show or change a contact's email address",
    "usage: ppl email <contact> [<email-address>]",
    &[
        flag(Some('d'), "delete", "delete", true, "delete email address"),
        flag(
            Some('p'),
            "preferred",
            "preferred",
            true,
            "mark address as preferred",
        ),
        flag(
            Some('P'),
            "not-preferred",
            "preferred",
            false,
            "mark address as not preferred",
        ),
        arg(
            None,
            "format",
            "<format>",
            "format",
            "specify a custom output format",
        ),
    ],
);

impl App {
    pub(super) fn email(&self, args: &[String], options: &Options) -> Result<bool> {
        let storage = self.storage()?;
        let colors = self.colors("email");
        match (args.first(), args.get(1)) {
            (None, _) => {
                let book = storage.load_address_book()?;
                line(&format::address_book_email_addresses(&book, &colors));
            }
            (Some(id), None) => {
                let contact = storage.require_contact(id)?;
                let output = match options.str("format") {
                    None => format::contact_email_addresses(&contact, &colors),
                    Some(f) => contact
                        .email_addresses
                        .iter()
                        .map(|e| format::custom_email_address(f, e))
                        .collect::<Vec<_>>()
                        .join("\n"),
                };
                line(&output);
            }
            (Some(id), Some(address)) => {
                let mut contact = storage.require_contact(id)?;
                if options.is_set("delete") {
                    contact.email_addresses.retain(|e| &e.address != address);
                } else {
                    let exists = contact
                        .email_addresses
                        .iter()
                        .any(|e| &e.address == address);
                    if !exists {
                        contact.email_addresses.push(EmailAddress::new(address));
                    }
                    match options.flag("preferred") {
                        Some(true) => {
                            for e in &mut contact.email_addresses {
                                e.preferred = &e.address == address;
                            }
                        }
                        Some(false) => {
                            for e in contact
                                .email_addresses
                                .iter_mut()
                                .filter(|e| &e.address == address)
                                .take(1)
                            {
                                e.preferred = false;
                            }
                        }
                        None => {}
                    }
                }
                storage.save_contact(&contact)?;
            }
        }
        Ok(true)
    }
}
