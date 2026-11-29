use calcard_next::vcard::VCardEntry;
use chrono::{Datelike, NaiveDate};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Name {
    pub full: String,
    pub given: String,
    pub family: String,
    pub middle: String,
    pub prefix: String,
    pub suffix: String,
}

impl Name {
    /// Splits a full name into given and family names, as `ppl add` does.
    pub fn parse(full_name: &str) -> Name {
        let mut parts = full_name.split_whitespace();
        let given = parts.next().unwrap_or("").to_string();
        let family = parts.collect::<Vec<_>>().join(" ");
        Name {
            full: full_name.to_string(),
            given,
            family,
            ..Name::default()
        }
    }
}

/// A birthday, which may be missing its year.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Birthday {
    pub year: Option<i32>,
    pub month: u32,
    pub day: u32,
}

impl Birthday {
    /// Validates the date, using a leap year to check yearless dates so that
    /// 29 February is allowed.
    pub fn new(year: Option<i32>, month: u32, day: u32) -> Option<Birthday> {
        NaiveDate::from_ymd_opt(year.unwrap_or(2000), month, day)?;
        Some(Birthday { year, month, day })
    }

    #[cfg(test)]
    pub fn from_date(d: NaiveDate) -> Birthday {
        Birthday {
            year: Some(d.year()),
            month: d.month(),
            day: d.day(),
        }
    }
}

impl std::fmt::Display for Birthday {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.year {
            Some(y) => write!(f, "{y:04}-{:02}-{:02}", self.month, self.day),
            None => write!(f, "--{:02}-{:02}", self.month, self.day),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EmailAddress {
    pub address: String,
    pub preferred: bool,
    /// vCard 4.0 TYPE values, such as `home` or `work`.
    pub types: Vec<String>,
}

impl EmailAddress {
    pub fn new(address: &str) -> EmailAddress {
        EmailAddress {
            address: address.to_string(),
            preferred: false,
            types: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PhoneNumber {
    pub number: String,
    /// vCard 4.0 TYPE values, such as `cell` or `voice`.
    pub types: Vec<String>,
    pub preferred: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PostalAddress {
    pub id: String,
    pub preferred: bool,
    pub country: String,
    pub locality: String,
    pub street: String,
    pub po_box: String,
    pub postal_code: String,
    pub region: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Contact {
    pub id: String,
    pub name: Name,
    pub nicknames: Vec<String>,
    pub email_addresses: Vec<EmailAddress>,
    pub birthday: Option<Birthday>,
    pub phone_numbers: Vec<PhoneNumber>,
    pub organizations: Vec<String>,
    pub titles: Vec<String>,
    pub roles: Vec<String>,
    pub postal_addresses: Vec<PostalAddress>,
    pub urls: Vec<String>,
    pub categories: Vec<String>,
    /// vCard properties ppl doesn't manage, such as PHOTO, NOTE and UID,
    /// kept so that saving a contact doesn't lose them.
    pub other: Vec<VCardEntry>,
}

impl Contact {
    pub fn age(&self, on: NaiveDate) -> Option<i32> {
        let b = self.birthday?;
        let year = b.year?;
        let had_birthday = on.month() > b.month || (on.month() == b.month && on.day() >= b.day);
        Some(on.year() - year - if had_birthday { 0 } else { 1 })
    }

    pub fn preferred_email_address(&self) -> Option<&EmailAddress> {
        self.email_addresses.iter().find(|e| e.preferred)
    }

    pub fn preferred_phone_number(&self) -> Option<&PhoneNumber> {
        self.phone_numbers.iter().find(|p| p.preferred)
    }

    /// The preferred email address, or the first one if none is preferred.
    pub fn main_email_address(&self) -> Option<&EmailAddress> {
        self.preferred_email_address()
            .or_else(|| self.email_addresses.first())
    }
}

#[derive(Debug, Default)]
pub struct AddressBook {
    pub contacts: Vec<Contact>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    #[test]
    fn age_before_and_after_birthday() {
        let c = Contact {
            birthday: Some(Birthday::from_date(date(1980, 6, 15))),
            ..Contact::default()
        };
        assert_eq!(c.age(date(2020, 6, 14)), Some(39));
        assert_eq!(c.age(date(2020, 6, 15)), Some(40));
        assert_eq!(c.age(date(2020, 7, 1)), Some(40));
        assert_eq!(Contact::default().age(date(2020, 1, 1)), None);
        let yearless = Contact {
            birthday: Birthday::new(None, 6, 15),
            ..Contact::default()
        };
        assert_eq!(yearless.age(date(2020, 7, 1)), None);
    }

    #[test]
    fn birthday_validation_and_display() {
        assert_eq!(Birthday::new(None, 2, 29).unwrap().to_string(), "--02-29");
        assert_eq!(Birthday::new(Some(1981), 2, 29), None);
        assert_eq!(
            Birthday::new(Some(1980), 2, 3).unwrap().to_string(),
            "1980-02-03"
        );
    }

    #[test]
    fn parse_name() {
        let n = Name::parse("Bob Q Smith");
        assert_eq!(n.given, "Bob");
        assert_eq!(n.family, "Q Smith");
        assert_eq!(n.full, "Bob Q Smith");
        let n = Name::parse("");
        assert_eq!(n.given, "");
        assert_eq!(n.family, "");
    }
}
