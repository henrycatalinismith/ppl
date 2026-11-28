use super::*;

pub const COMMAND: Command = builtin(
    "ls",
    "List all contacts",
    "usage: ppl ls",
    &[
        arg(
            None,
            "format",
            "<format>",
            "format",
            "specify a custom output format",
        ),
        arg(
            None,
            "pretty",
            "<format>",
            "pretty",
            "specify a custom output format",
        ),
    ],
);

impl App {
    pub(super) fn ls(&self, options: &Options) -> Result<bool> {
        let book = self.storage()?.load_address_book()?;
        let format = if let Some(preset) = options.str("pretty") {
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
            options.str("format").map(String::from)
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
