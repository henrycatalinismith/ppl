use super::*;

pub const COMMAND: Command = builtin(
    "add",
    "Add a new contact",
    "usage: ppl add <contact> <name>",
    opts::none,
);

impl App {
    pub(super) fn add(&self, args: &[String]) -> Result<bool> {
        let id = args.first().ok_or_else(|| usage("No contact specified"))?;
        let name = args.get(1).ok_or_else(|| usage("No name specified"))?;
        let contact = Contact {
            id: id.clone(),
            name: Name::parse(name),
            ..Contact::default()
        };
        self.storage()?.save_contact(&contact)?;
        Ok(true)
    }
}
