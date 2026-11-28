use super::*;

#[derive(Args)]
pub(super) struct NameOptions {
    #[arg(value_name = "contact")]
    pub(super) contact: Option<String>,
    #[arg(value_name = "full-name")]
    pub(super) full_name: Option<String>,
    #[arg(short, long, value_name = "family-name(s)")]
    family: Option<String>,
    #[arg(short, long, value_name = "given-name(s)")]
    given: Option<String>,
    #[arg(short, long, value_name = "middle-name(s)")]
    middle: Option<String>,
    #[arg(short, long, value_name = "prefix")]
    prefix: Option<String>,
    #[arg(short, long, value_name = "suffix")]
    suffix: Option<String>,
}

impl App {
    pub(super) fn name(&self, options: &NameOptions) -> Result<bool> {
        let colors = self.colors("name");
        let storage = self.storage()?;
        let Some(id) = &options.contact else {
            let book = storage.load_address_book()?;
            line(&format::address_book_names(&book, &colors));
            return Ok(true);
        };
        let mut contact = storage.require_contact(id)?;
        if options.full_name.is_none()
            && [
                &options.family,
                &options.given,
                &options.middle,
                &options.prefix,
                &options.suffix,
            ]
            .iter()
            .all(|o| o.is_none())
        {
            let name = format::name_full_only(&contact, &colors);
            if name.is_empty() {
                return Ok(false);
            }
            line(&name);
            return Ok(true);
        }
        let name = &mut contact.name;
        if let Some(full) = &options.full_name {
            name.full = full.clone();
        }
        for (value, field) in [
            (&options.given, &mut name.given),
            (&options.family, &mut name.family),
            (&options.middle, &mut name.middle),
            (&options.prefix, &mut name.prefix),
            (&options.suffix, &mut name.suffix),
        ] {
            if let Some(v) = value {
                *field = v.clone();
            }
        }
        storage.save_contact(&contact)?;
        Ok(true)
    }
}
