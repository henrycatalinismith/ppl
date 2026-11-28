use super::*;

impl App {
    pub(super) fn migrate(&self) -> Result<bool> {
        for (id, migration) in self.storage()?.migrate()? {
            line(&id);
            for (old, new) in migration.renamed_addresses {
                error_line(&format!(
                    "{id}: address '{old}' is now '{new}' because vCard 4.0 only allows home and work"
                ));
            }
        }
        Ok(true)
    }
}
