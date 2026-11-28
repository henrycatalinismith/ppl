use super::*;

pub const COMMAND: Command = builtin(
    "mutt",
    "Integration with mutt's query_command",
    "usage: ppl mutt <query>",
    MuttOptions::augment_args,
);

#[derive(Args)]
pub(super) struct MuttOptions {
    /// Turn off case sensitivity
    #[arg(short, long)]
    ignore_case: bool,
}

impl App {
    pub(super) fn mutt(&self, args: &[String], options: &MuttOptions) -> Result<bool> {
        let query = args
            .first()
            .ok_or_else(|| usage("You must provide a query"))?;
        let ignore_case = options.ignore_case;
        let matches_query = |s: &str| {
            if ignore_case {
                s.to_lowercase().contains(&query.to_lowercase())
            } else {
                s.contains(query.as_str())
            }
        };

        let book = self.storage()?.load_address_book()?;
        let mut matches = AddressBook::default();
        for contact in &book.contacts {
            if contact.email_addresses.is_empty() {
                continue;
            }
            if matches_query(&contact.name.full) {
                matches.contacts.push(contact.clone());
                continue;
            }
            let addresses: Vec<EmailAddress> = contact
                .email_addresses
                .iter()
                .filter(|e| matches_query(&e.address))
                .cloned()
                .collect();
            if !addresses.is_empty() {
                matches.contacts.push(Contact {
                    email_addresses: addresses,
                    ..contact.clone()
                });
            }
        }

        if matches.contacts.is_empty() {
            line("No matches");
            return Ok(false);
        }
        let count =
            |b: &AddressBook| -> usize { b.contacts.iter().map(|c| c.email_addresses.len()).sum() };
        let summary = format!(
            "Searching address book... {} email addresses... {} matching:",
            count(&book),
            count(&matches)
        );
        let output = format!("{summary}\n{}", format::address_book_mutt_query(&matches));
        line(output.trim());
        Ok(true)
    }
}
