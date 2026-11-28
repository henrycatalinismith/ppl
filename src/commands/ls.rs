use super::*;

pub const COMMAND: Command = builtin(
    "ls",
    "List all contacts",
    "usage: ppl ls",
    LsOptions::augment_args,
);

#[derive(Args)]
pub(super) struct LsOptions {
    /// specify a custom output format
    #[arg(long, value_name = "<format>")]
    format: Option<String>,
    /// specify a custom output format
    #[arg(long, value_name = "<format>")]
    pretty: Option<String>,
}

impl App {
    pub(super) fn ls(&self, options: &LsOptions) -> Result<bool> {
        let book = self.storage()?.load_address_book()?;
        let format = if let Some(preset) = options.pretty.as_deref() {
            let presets = self
                .config
                .pretty()
                .ok_or_else(|| Error::Other("undefined method '[]' for nil".into()))?;
            match presets.get(preset) {
                Some(Value::Str(f)) => Some(f.clone()),
                Some(v) => {
                    return Err(Error::Other(format!(
                        "undefined method 'scan' for {}",
                        v.ruby_description()
                    )))
                }
                None => return Err(Error::Other("undefined method 'scan' for nil".into())),
            }
        } else {
            options.format.clone()
        };
        let output = match format {
            Some(f) => book
                .contacts
                .iter()
                .map(|c| format::custom_contact(&f, c, self.today))
                .collect::<Vec<_>>()
                .join("\n"),
            None => format::address_book_one_line(&book, &self.colors("ls")),
        };
        line(&output);
        Ok(true)
    }
}
