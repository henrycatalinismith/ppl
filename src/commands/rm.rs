use super::*;

pub const COMMAND: Command = builtin(
    "rm",
    "Delete a contact",
    "usage: ppl rm <contact>",
    opts::none,
);

impl App {
    pub(super) fn rm(&self, args: &[String]) -> Result<bool> {
        let id = args.first().ok_or_else(|| usage("No contact specified"))?;
        let storage = self.storage()?;
        let contact = storage.require_contact(id)?;
        storage.delete_contact(&contact)?;
        Ok(true)
    }
}
