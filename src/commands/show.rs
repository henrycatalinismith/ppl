use super::*;

pub const COMMAND: Command = builtin(
    "show",
    "Display the full details of a contact",
    "usage: ppl show <contact>",
    opts::none,
);

impl App {
    pub(super) fn show(&self, args: &[String]) -> Result<bool> {
        let id = args.first().ok_or_else(|| usage("No contact specified"))?;
        let contact = self.storage()?.require_contact(id)?;
        line(&format::contact_full(&contact));
        Ok(true)
    }
}
