use super::*;

pub const COMMAND: Command = builtin(
    "phone",
    "List, show or change phone numbers",
    "usage: ppl phone <contact> [<number>]",
    &[
        flag(Some('d'), "delete", "delete", true, "delete phone number"),
        arg(
            Some('t'),
            "type",
            "<type>",
            "type",
            "set the phone number's type",
        ),
        flag(
            Some('p'),
            "preferred",
            "preferred",
            true,
            "mark phone number as preferred",
        ),
        flag(
            Some('P'),
            "not-preferred",
            "preferred",
            false,
            "mark phone number as not preferred",
        ),
    ],
);

impl App {
    pub(super) fn phone(&self, args: &[String], options: &Options) -> Result<bool> {
        let storage = self.storage()?;
        let colors = self.colors("phone");
        match (args.first(), args.get(1)) {
            (None, _) => {
                let book = storage.load_address_book()?;
                line(&format::address_book_phone_numbers(&book, &colors));
            }
            (Some(id), None) => {
                let contact = storage.require_contact(id)?;
                line(&format::contact_phone_numbers(&contact, &colors));
            }
            (Some(id), Some(number)) => {
                let mut contact = storage.require_contact(id)?;
                if options.is_set("delete") {
                    contact.phone_numbers.retain(|p| &p.number != number);
                } else {
                    let exists = contact.phone_numbers.iter().any(|p| &p.number == number);
                    if !exists {
                        contact.phone_numbers.push(PhoneNumber {
                            number: number.clone(),
                            ..PhoneNumber::default()
                        });
                    }
                    let mut targets: Vec<usize> = contact
                        .phone_numbers
                        .iter()
                        .enumerate()
                        .filter(|(_, p)| &p.number == number)
                        .map(|(i, _)| i)
                        .collect();
                    if !exists {
                        targets = vec![contact.phone_numbers.len() - 1];
                    }
                    for i in targets {
                        if let Some(t) = options.str("type") {
                            contact.phone_numbers[i].kind = Some(t.to_string());
                        }
                        match options.flag("preferred") {
                            Some(true) => {
                                for p in &mut contact.phone_numbers {
                                    p.preferred = &p.number == number;
                                }
                            }
                            Some(false) => contact.phone_numbers[i].preferred = false,
                            None => {}
                        }
                    }
                }
                storage.save_contact(&contact)?;
            }
        }
        Ok(true)
    }
}
