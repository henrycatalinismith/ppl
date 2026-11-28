use super::*;

const PO_BOX: Switch = Switch {
    show_short: false,
    ..arg(Some('p'), "po-box", "<po-box>", "po_box", "")
};

pub const COMMAND: Command = builtin(
    "post",
    "List, show or change postal addresses",
    "usage: ppl post <contact> [address]",
    &[
        arg(Some('s'), "street", "<street-address>", "street", ""),
        arg(Some('z'), "postal-code", "<postal-code>", "postal_code", ""),
        PO_BOX,
        arg(Some('l'), "locality", "<locality>", "locality", ""),
        arg(Some('r'), "region", "<region>", "region", ""),
        arg(Some('c'), "country", "<country>", "country", ""),
        flag(Some('d'), "delete", "delete", true, ""),
        arg(Some('m'), "move", "<new-id>", "new_id", ""),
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
    ],
);

impl App {
    pub(super) fn post(&self, args: &[String], options: &Options) -> Result<bool> {
        let storage = self.storage()?;
        let Some(id) = args.first() else {
            let book = storage.load_address_book()?;
            line(&format::address_book_postal_addresses(
                &book,
                &self.colors("post"),
            ));
            return Ok(true);
        };
        let mut contact = storage.require_contact(id)?;
        let Some(address_id) = args.get(1) else {
            let output = format::contact_postal_addresses(&contact);
            if output.is_empty() {
                return Ok(false);
            }
            line(&output);
            return Ok(true);
        };

        if options.is_set("delete") {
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
                if let Some(new_id) = options.str("new_id") {
                    if contact.postal_addresses.iter().any(|a| a.id == new_id) {
                        return Err(Error::Other(format!(
                            "Address '{new_id}' is already in use"
                        )));
                    }
                    contact.postal_addresses[i].id = new_id.to_string();
                }
            }
            None => {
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

fn update_postal_address(addresses: &mut [PostalAddress], i: usize, options: &Options) {
    let address = &mut addresses[i];
    for (key, field) in [
        ("country", &mut address.country),
        ("locality", &mut address.locality),
        ("po_box", &mut address.po_box),
        ("postal_code", &mut address.postal_code),
        ("region", &mut address.region),
        ("street", &mut address.street),
    ] {
        if let Some(v) = options.str(key) {
            *field = v.to_string();
        }
    }
    let id = address.id.clone();
    match options.flag("preferred") {
        Some(true) => {
            for a in addresses.iter_mut() {
                a.preferred = a.id == id;
            }
        }
        Some(false) => addresses[i].preferred = false,
        None => {}
    }
}
