use super::*;

#[derive(Args)]
pub(super) struct PostOptions {
    #[arg(value_name = "contact")]
    pub(super) contact: Option<String>,
    #[arg(value_name = "address")]
    pub(super) address: Option<String>,
    #[arg(short, long, value_name = "street-address")]
    street: Option<String>,
    #[arg(short = 'z', long, value_name = "postal-code")]
    postal_code: Option<String>,
    #[arg(long, value_name = "po-box")]
    po_box: Option<String>,
    #[arg(short, long, value_name = "locality")]
    locality: Option<String>,
    #[arg(short, long, value_name = "region")]
    region: Option<String>,
    #[arg(short, long, value_name = "country")]
    country: Option<String>,
    #[arg(short, long)]
    delete: bool,
    #[arg(short = 'm', long = "move", value_name = "new-id")]
    new_id: Option<String>,
    /// mark address as preferred
    #[arg(short = 'p', long, overrides_with = "not_preferred")]
    preferred: bool,
    /// mark address as not preferred
    #[arg(short = 'P', long, overrides_with = "preferred")]
    not_preferred: bool,
}

impl PostOptions {
    fn is_empty(&self) -> bool {
        !self.delete
            && !self.preferred
            && !self.not_preferred
            && [
                &self.street,
                &self.postal_code,
                &self.po_box,
                &self.locality,
                &self.region,
                &self.country,
                &self.new_id,
            ]
            .iter()
            .all(|o| o.is_none())
    }
}

impl App {
    pub(super) fn post(&self, options: &PostOptions) -> Result<bool> {
        let storage = self.storage()?;
        let Some(id) = &options.contact else {
            let book = storage.load_address_book()?;
            line(&format::address_book_postal_addresses(
                &book,
                &self.colors("post"),
            ));
            return Ok(true);
        };
        let mut contact = storage.require_contact(id)?;
        let Some(address_id) = &options.address else {
            let output = format::contact_postal_addresses(&contact);
            if output.is_empty() {
                return Ok(false);
            }
            line(&output);
            return Ok(true);
        };

        if options.delete {
            if !contact.postal_addresses.iter().any(|a| &a.id == address_id) {
                return Err(Error::PostalAddressNotFound(address_id.clone()));
            }
            contact.postal_addresses.retain(|a| &a.id != address_id);
            storage.save_contact(&contact)?;
            return Ok(true);
        }

        if options.is_empty() {
            let address = contact
                .postal_addresses
                .iter()
                .find(|a| &a.id == address_id)
                .ok_or_else(|| Error::PostalAddressNotFound(address_id.clone()))?;
            line(&format::postal_address_multi_line(address));
            return Ok(true);
        }

        match contact
            .postal_addresses
            .iter()
            .position(|a| &a.id == address_id)
        {
            Some(i) => {
                update_postal_address(&mut contact.postal_addresses, i, options);
                if let Some(new_id) = &options.new_id {
                    require_address_type(new_id)?;
                    if contact.postal_addresses.iter().any(|a| &a.id == new_id) {
                        return Err(Error::Other(format!(
                            "Address '{new_id}' is already in use"
                        )));
                    }
                    contact.postal_addresses[i].id = new_id.to_string();
                }
            }
            None => {
                require_address_type(address_id)?;
                contact.postal_addresses.push(PostalAddress {
                    id: address_id.clone(),
                    ..PostalAddress::default()
                });
                let i = contact.postal_addresses.len() - 1;
                update_postal_address(&mut contact.postal_addresses, i, options);
            }
        }
        storage.save_contact(&contact)?;
        Ok(true)
    }
}

fn require_address_type(id: &str) -> Result<()> {
    if vcard::is_address_type(id) {
        Ok(())
    } else {
        Err(usage(&format!(
            "Invalid address '{id}': vCard 4.0 only allows 'home' or 'work'"
        )))
    }
}

fn update_postal_address(addresses: &mut [PostalAddress], i: usize, options: &PostOptions) {
    let address = &mut addresses[i];
    for (value, field) in [
        (&options.country, &mut address.country),
        (&options.locality, &mut address.locality),
        (&options.po_box, &mut address.po_box),
        (&options.postal_code, &mut address.postal_code),
        (&options.region, &mut address.region),
        (&options.street, &mut address.street),
    ] {
        if let Some(v) = value {
            *field = v.clone();
        }
    }
    let id = address.id.clone();
    match preferred(options.preferred, options.not_preferred) {
        Some(true) => {
            for a in addresses.iter_mut() {
                a.preferred = a.id == id;
            }
        }
        Some(false) => addresses[i].preferred = false,
        None => {}
    }
}
