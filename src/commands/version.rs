use super::*;

impl App {
    pub(super) fn version(&self) -> Result<bool> {
        line(&format!("ppl version {VERSION}"));
        Ok(true)
    }
}
