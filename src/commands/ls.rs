use super::*;

#[derive(Args)]
pub(super) struct LsOptions {
    /// only list contacts matching every filter, e.g. org:acme or cat:friends
    #[arg(value_name = "field:value")]
    filters: Vec<String>,
    /// specify a custom output format
    #[arg(long, value_name = "format")]
    format: Option<String>,
    /// specify a custom output format
    #[arg(long, value_name = "format")]
    pretty: Option<String>,
}

enum Filter {
    Org(String),
    Category(String),
}

impl Filter {
    fn parse(s: &str) -> Result<Filter> {
        let (field, value) = s
            .split_once(':')
            .ok_or_else(|| Error::Other(format!("invalid filter: {s} (expected field:value)")))?;
        match field {
            "org" => Ok(Filter::Org(value.to_lowercase())),
            "cat" | "category" => Ok(Filter::Category(value.to_lowercase())),
            _ => Err(Error::Other(format!("unknown filter field: {field}"))),
        }
    }

    fn matches(&self, contact: &Contact) -> bool {
        match self {
            Filter::Org(value) => contact
                .organizations
                .iter()
                .any(|o| o.to_lowercase() == *value),
            Filter::Category(value) => contact
                .categories
                .iter()
                .any(|c| c.to_lowercase() == *value),
        }
    }
}

impl App {
    pub(super) fn ls(&self, options: &LsOptions) -> Result<bool> {
        let filters = options
            .filters
            .iter()
            .map(|f| Filter::parse(f))
            .collect::<Result<Vec<_>>>()?;
        let mut book = self.storage()?.load_address_book()?;
        book.contacts
            .retain(|c| filters.iter().all(|f| f.matches(c)));
        let format = if let Some(preset) = options.pretty.as_deref() {
            let preset = self
                .config
                .pretty()
                .and_then(|p| p.get(preset))
                .ok_or_else(|| Error::Other(format!("unknown pretty format: {preset}")))?;
            Some(preset.clone())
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
