use super::*;

pub const COMMAND: Command = builtin(
    "init",
    "Create an empty address book",
    "usage: ppl init [directory]",
    opts::none,
);

impl App {
    pub(super) fn init(&self, args: &[String]) -> Result<bool> {
        let path = match args.first() {
            Some(p) => std::path::PathBuf::from(p),
            None => std::env::current_dir()?,
        };
        Git::create_address_book(&path)?;
        if !self.config.has_default_address_book() {
            let path = crate::config::expand_path(&path.to_string_lossy());
            self.config.set_default_address_book(&path)?;
        }
        Ok(true)
    }
}
