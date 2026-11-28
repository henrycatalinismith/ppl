use super::*;

pub const COMMAND: Command = builtin(
    "mv",
    "Rename a contact",
    "usage: ppl mv <contact> <new ID>",
    opts::none,
);

impl App {
    pub(super) fn mv(&self, args: &[String]) -> Result<bool> {
        let old_id = args.first().ok_or_else(|| usage("No contact specified"))?;
        let new_id = args.get(1).ok_or_else(|| usage("No new ID specified"))?;
        let storage = self.storage()?;
        let mut contact = storage.require_contact(old_id)?;
        if storage.load_contact(new_id)?.is_some() {
            error_line(&format!("There is already a contact with ID '{new_id}'"));
            return Ok(false);
        }
        storage.delete_contact(&contact)?;
        contact.id = new_id.clone();
        storage.save_contact(&contact)?;
        Ok(true)
    }
}
