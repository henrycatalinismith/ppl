use super::*;

pub const COMMAND: Command = builtin(
    "name",
    "List, show or change names",
    "usage: ppl name <contact> [<name>]",
    &[
        arg(Some('f'), "family", "<family-name(s)>", "family", ""),
        arg(Some('g'), "given", "<given-name(s)>", "given", ""),
        arg(Some('m'), "middle", "<middle-name(s)>", "middle", ""),
        arg(Some('p'), "prefix", "<prefix>", "prefix", ""),
        arg(Some('s'), "suffix", "<suffix>", "suffix", ""),
    ],
);

impl App {
    pub(super) fn name(&self, args: &[String], options: &Options) -> Result<bool> {
        let colors = self.colors("name");
        let storage = self.storage()?;
        let Some(id) = args.first() else {
            let book = storage.load_address_book()?;
            line(&format::address_book_names(&book, &colors));
            return Ok(true);
        };
        let mut contact = storage.require_contact(id)?;
        if args.get(1).is_none() && options.is_empty() {
            let name = format::name_full_only(&contact, &colors);
            if name.is_empty() {
                return Ok(false);
            }
            line(&name);
            return Ok(true);
        }
        let name = &mut contact.name;
        if let Some(full) = args.get(1) {
            name.full = full.clone();
        }
        for (key, field) in [
            ("given", &mut name.given),
            ("family", &mut name.family),
            ("middle", &mut name.middle),
            ("prefix", &mut name.prefix),
            ("suffix", &mut name.suffix),
        ] {
            if let Some(v) = options.str(key) {
                *field = v.to_string();
            }
        }
        storage.save_contact(&contact)?;
        Ok(true)
    }
}
