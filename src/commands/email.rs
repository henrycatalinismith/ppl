use super::*;

pub const COMMAND: Command = builtin(
    "email",
    "Show or change a contact's email address",
    "usage: ppl email <contact> [<email-address>]",
    EmailOptions::augment_args,
);

#[derive(Args)]
pub(super) struct EmailOptions {
    /// delete email address
    #[arg(short, long)]
    delete: bool,
    /// mark address as preferred
    #[arg(short = 'p', long, overrides_with = "not_preferred")]
    preferred: bool,
    /// mark address as not preferred
    #[arg(short = 'P', long, overrides_with = "preferred")]
    not_preferred: bool,
    /// specify a custom output format
    #[arg(long, value_name = "<format>")]
    format: Option<String>,
}

impl App {
    pub(super) fn email(&self, args: &[String], options: &EmailOptions) -> Result<bool> {
        let storage = self.storage()?;
        let colors = self.colors("email");
        match (args.first(), args.get(1)) {
            (None, _) => {
                let book = storage.load_address_book()?;
                line(&format::address_book_email_addresses(&book, &colors));
            }
            (Some(id), None) => {
                let contact = storage.require_contact(id)?;
                let output = match options.format.as_deref() {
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
                if options.delete {
                    contact.email_addresses.retain(|e| &e.address != address);
                } else {
                    let exists = contact
                        .email_addresses
                        .iter()
                        .any(|e| &e.address == address);
                    if !exists {
                        contact.email_addresses.push(EmailAddress::new(address));
                    }
                    match preferred(options.preferred, options.not_preferred) {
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
