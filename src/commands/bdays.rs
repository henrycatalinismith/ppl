use super::*;

#[derive(Args)]
pub(super) struct BdaysOptions {
    /// How many days ahead to look
    #[arg(value_name = "days", default_value_t = 30)]
    pub(super) days: u32,
}

impl App {
    pub(super) fn bdays(&self, options: &BdaysOptions) -> Result<bool> {
        let colors = self.colors("bdays");
        let book = self.storage()?.load_address_book()?;
        let list = format::address_book_upcoming_birthdays(
            &book,
            &colors,
            self.today,
            options.days.into(),
        );
        if list.is_empty() {
            return Ok(false);
        }
        line(&list);
        Ok(true)
    }
}
