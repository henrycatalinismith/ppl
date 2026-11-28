use super::*;

pub const COMMAND: Command = builtin(
    "name",
    "List, show or change names",
    "usage: ppl name <contact> [<name>]",
    NameOptions::augment_args,
);

#[derive(Args)]
pub(super) struct NameOptions {
    #[arg(short, long, value_name = "<family-name(s)>")]
    family: Option<String>,
    #[arg(short, long, value_name = "<given-name(s)>")]
    given: Option<String>,
    #[arg(short, long, value_name = "<middle-name(s)>")]
    middle: Option<String>,
    #[arg(short, long, value_name = "<prefix>")]
    prefix: Option<String>,
    #[arg(short, long, value_name = "<suffix>")]
    suffix: Option<String>,
}

impl App {
    pub(super) fn name(&self, args: &[String], options: &NameOptions) -> Result<bool> {
        let colors = self.colors("name");
        let storage = self.storage()?;
        let Some(id) = args.first() else {
            let book = storage.load_address_book()?;
            line(&format::address_book_names(&book, &colors));
            return Ok(true);
        };
        let mut contact = storage.require_contact(id)?;
        if args.get(1).is_none()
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
        if let Some(full) = args.get(1) {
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
