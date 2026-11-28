use super::*;

#[derive(Args)]
pub(super) struct PhoneOptions {
    #[arg(value_name = "contact")]
    pub(super) contact: Option<String>,
    #[arg(value_name = "number")]
    pub(super) number: Option<String>,
    /// delete phone number
    #[arg(short, long)]
    delete: bool,
    /// set the phone number's types, separated by commas
    #[arg(short, long, value_name = "type")]
    r#type: Option<String>,
    /// mark phone number as preferred
    #[arg(short = 'p', long, overrides_with = "not_preferred")]
    preferred: bool,
    /// mark phone number as not preferred
    #[arg(short = 'P', long, overrides_with = "preferred")]
    not_preferred: bool,
}

impl App {
    pub(super) fn phone(&self, options: &PhoneOptions) -> Result<bool> {
        let storage = self.storage()?;
        let colors = self.colors("phone");
        match (&options.contact, &options.number) {
            (None, _) => {
                let book = storage.load_address_book()?;
                line(&format::address_book_phone_numbers(&book, &colors));
            }
            (Some(id), None) => {
                let contact = storage.require_contact(id)?;
                line(&format::contact_phone_numbers(&contact, &colors));
            }
            (Some(id), Some(number)) => {
                let number = &vcard::normalize_number(number);
                let mut contact = storage.require_contact(id)?;
                if options.delete {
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
                        if let Some(t) = options.r#type.as_deref() {
                            contact.phone_numbers[i].types = vcard::tel_types(t);
                        }
                        match preferred(options.preferred, options.not_preferred) {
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
