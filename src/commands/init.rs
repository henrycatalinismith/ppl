use super::*;

#[derive(Args)]
pub(super) struct InitOptions {
    #[arg(value_name = "directory")]
    pub(super) directory: Option<String>,
}

impl App {
    pub(super) fn init(&self, options: &InitOptions) -> Result<bool> {
        let path = match &options.directory {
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
