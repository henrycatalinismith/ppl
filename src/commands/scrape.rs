use super::*;

pub const COMMAND: Command = builtin(
    "scrape",
    "Scrape contact details from stdin",
    "usage: ppl scrape [<options>]",
    &[
        flag(
            Some('q'),
            "quiet",
            "quiet",
            true,
            "Add contacts to the address book without prompting",
        ),
        flag(
            Some('s'),
            "sender",
            "sender",
            true,
            "Scrape the sender's contact details",
        ),
    ],
);

impl App {
    pub(super) fn scrape(&self, options: &Options) -> Result<bool> {
        let mut email = Vec::new();
        io::stdin().read_to_end(&mut email)?;
        let mut contacts = Vec::new();
        if options.is_set("sender") {
            contacts.extend(self.scrape_sender(&email)?);
        }
        for contact in contacts {
            if options.is_set("quiet") || confirm_contact(&contact)? {
                self.storage()?.save_contact(&contact)?;
            }
        }
        Ok(true)
    }

    fn scrape_sender(&self, email: &[u8]) -> Result<Option<Contact>> {
        let Some(message) = mail_parser::MessageParser::default().parse(email) else {
            return Ok(None);
        };
        let Some(from) = message.from().and_then(|f| f.first()) else {
            return Ok(None);
        };
        let address = from.address().unwrap_or_default().to_string();
        let display_name = from.name().map(String::from);
        let id = match &display_name {
            Some(name) => {
                let base = name.to_lowercase().replace(' ', "_");
                let mut id = base.clone();
                let mut suffix = 0;
                while self.storage()?.load_contact(&id)?.is_some() {
                    suffix += 1;
                    id = format!("{base}_{suffix}");
                }
                id
            }
            None => address.clone(),
        };
        Ok(Some(Contact {
            name: Name {
                full: display_name.unwrap_or_else(|| id.clone()),
                ..Name::default()
            },
            id,
            email_addresses: vec![EmailAddress::new(&address)],
            ..Contact::default()
        }))
    }
}

/// Asks whether to add a scraped contact, reading the answer from the
/// terminal since stdin holds the email.
fn confirm_contact(contact: &Contact) -> Result<bool> {
    let email = contact
        .email_addresses
        .first()
        .map(|e| e.address.as_str())
        .unwrap_or_default();
    print!(
        "Add \"{} <{}>\" to your address book [Y/n]? ",
        contact.name.full, email
    );
    io::stdout().flush()?;
    let tty = std::fs::File::open("/dev/tty")?;
    let mut answer = String::new();
    if io::BufReader::new(tty).read_line(&mut answer)? == 0 {
        return Err(Error::Other("undefined method 'downcase' for nil".into()));
    }
    Ok(answer.trim_end_matches(['\n', '\r']).to_lowercase() != "n")
}
