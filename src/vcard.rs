//! Maps between ppl's contacts and vCard 3.0, using calcard for the parsing
//! and writing.

use calcard_next::common::PartialDateTime;
use calcard_next::vcard::{
    VCard, VCardEntry, VCardParameter, VCardParameterName, VCardParameterValue, VCardProperty,
    VCardValue, VCardVersion,
};
use chrono::{Datelike, Local, NaiveDate};
use sha1::{Digest, Sha1};

use crate::entity::{Contact, EmailAddress, Name, PhoneNumber, PostalAddress};

#[derive(Debug, PartialEq)]
pub enum VcardError {
    /// The card parsed but is missing data ppl needs.
    Invalid(String),
    /// The card couldn't be parsed at all.
    Other(String),
}

type Result<T> = std::result::Result<T, VcardError>;

fn value_text(v: &VCardValue) -> String {
    match v {
        VCardValue::Component(parts) => parts.join(","),
        VCardValue::Binary(_) => v.clone().into_uri().unwrap_or_default(),
        _ => v.as_text().unwrap_or_default().to_string(),
    }
}

fn texts(e: &VCardEntry) -> Vec<String> {
    e.values.iter().map(value_text).collect()
}

fn text(e: &VCardEntry) -> String {
    texts(e).join(",")
}

fn types(e: &VCardEntry) -> Vec<String> {
    e.params
        .iter()
        .filter(|p| p.name == VCardParameterName::Type)
        .map(|p| p.value.clone().into_text().to_lowercase())
        .collect()
}

fn is_pref(e: &VCardEntry) -> bool {
    e.params.iter().any(|p| p.name == VCardParameterName::Pref)
        || types(e).iter().any(|t| t == "pref")
}

fn push_uniq(list: &mut Vec<String>, item: String) {
    if !list.contains(&item) {
        list.push(item);
    }
}

struct Card(VCard);

impl Card {
    fn named<'a>(&'a self, prop: &'a VCardProperty) -> impl Iterator<Item = &'a VCardEntry> + 'a {
        self.0.entries.iter().filter(move |e| &e.name == prop)
    }

    /// Picks the entry to use for a single-valued property: valued entries
    /// over empty ones, then preferred entries over the rest.
    fn pick(&self, prop: VCardProperty) -> Option<&VCardEntry> {
        let prop = &prop;
        let all: Vec<&VCardEntry> = self.0.entries.iter().filter(|e| &e.name == prop).collect();
        let valued: Vec<&VCardEntry> = all
            .iter()
            .copied()
            .filter(|e| {
                texts(e).iter().any(|t| !t.is_empty())
                    || e.values
                        .iter()
                        .any(|v| matches!(v, VCardValue::PartialDateTime(_)))
            })
            .collect();
        let pool = if valued.is_empty() { all } else { valued };
        pool.iter()
            .copied()
            .find(|e| is_pref(e))
            .or(pool.first().copied())
    }

    fn birthday(&self) -> Option<NaiveDate> {
        let e = self.pick(VCardProperty::Bday)?;
        let dt = e.values.iter().find_map(|v| v.as_partial_date_time())?;
        let year = match dt.year {
            Some(y) if y >= 1900 => y as i32,
            _ => Local::now().year(),
        };
        NaiveDate::from_ymd_opt(year, dt.month? as u32, dt.day? as u32)
    }

    fn name(&self) -> Result<Name> {
        let n = self
            .pick(VCardProperty::N)
            .ok_or_else(|| VcardError::Invalid("Missing mandatory N field".into()))?;
        let parts = texts(n);
        let part = |i: usize| parts.get(i).cloned().unwrap_or_default();
        let full = self
            .pick(VCardProperty::Fn)
            .map(|f| text(f).trim().to_string())
            .unwrap_or_default();
        Ok(Name {
            full,
            family: part(0),
            given: part(1),
            middle: part(2),
            prefix: part(3),
            suffix: part(4),
        })
    }

    fn emails(&self) -> Vec<EmailAddress> {
        self.named(&VCardProperty::Email)
            .filter_map(|e| {
                let address = text(e).trim().to_string();
                (!address.is_empty()).then(|| EmailAddress {
                    address,
                    preferred: is_pref(e),
                })
            })
            .collect()
    }

    fn telephones(&self) -> Vec<PhoneNumber> {
        self.named(&VCardProperty::Tel)
            .filter_map(|e| {
                let number = text(e).trim().to_string();
                if number.is_empty() {
                    return None;
                }
                let mut location: Vec<String> = Vec::new();
                let mut nonstandard: Vec<String> = Vec::new();
                for t in types(e) {
                    match t.as_str() {
                        "home" | "work" | "cell" | "car" | "pager" => push_uniq(&mut location, t),
                        "voice" | "fax" | "video" | "msg" | "bbs" | "modem" | "isdn" | "pcs"
                        | "text" | "textphone" | "pref" => {}
                        _ => push_uniq(&mut nonstandard, t),
                    }
                }
                for t in nonstandard {
                    push_uniq(&mut location, t);
                }
                let kind = location.concat();
                Some(PhoneNumber {
                    number,
                    kind: (!kind.is_empty()).then_some(kind),
                    preferred: is_pref(e),
                })
            })
            .collect()
    }

    fn addresses(&self) -> Vec<PostalAddress> {
        self.named(&VCardProperty::Adr)
            .map(|e| {
                let parts = texts(e);
                let part = |i: usize| parts.get(i).cloned().unwrap_or_default();
                let mut location: Vec<String> = Vec::new();
                let mut delivery: Vec<String> = Vec::new();
                let mut nonstandard: Vec<String> = Vec::new();
                for t in types(e) {
                    match t.as_str() {
                        "home" | "work" => push_uniq(&mut location, t),
                        "postal" | "parcel" | "dom" | "intl" => push_uniq(&mut delivery, t),
                        "pref" => {}
                        _ => push_uniq(&mut nonstandard, t),
                    }
                }
                for t in nonstandard {
                    push_uniq(&mut location, t);
                }
                let mut address = PostalAddress {
                    id: location.concat(),
                    preferred: is_pref(e),
                    po_box: part(0),
                    street: part(2),
                    locality: part(3),
                    region: part(4),
                    postal_code: part(5),
                    country: part(6),
                };
                if address.id.is_empty() {
                    let hashed = [
                        address.country.as_str(),
                        &delivery.concat(),
                        &address.locality,
                        &address.po_box,
                        &address.postal_code,
                        &address.region,
                        &address.street,
                    ]
                    .concat();
                    let digest = Sha1::digest(hashed.as_bytes());
                    let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
                    address.id = hex[..7].to_string();
                }
                address
            })
            .collect()
    }

    /// Older ppl versions wrote nicknames separated by semicolons, so those
    /// are split as well as the standard commas.
    fn nicknames(&self) -> Vec<String> {
        let mut all: Vec<String> = Vec::new();
        for e in self.named(&VCardProperty::Nickname) {
            for t in texts(e) {
                for n in t.split([';', ',']) {
                    let n = n.trim();
                    if !n.is_empty() {
                        push_uniq(&mut all, n.to_string());
                    }
                }
            }
        }
        all
    }

    fn organizations(&self) -> Vec<String> {
        self.pick(VCardProperty::Org).map(texts).unwrap_or_default()
    }

    fn titles(&self) -> Vec<String> {
        self.named(&VCardProperty::Title)
            .map(text)
            .filter(|t| !t.is_empty())
            .collect()
    }

    fn roles(&self) -> Vec<String> {
        self.named(&VCardProperty::Role)
            .map(text)
            .filter(|r| !r.is_empty())
            .collect()
    }

    fn urls(&self) -> Vec<String> {
        self.named(&VCardProperty::Url)
            .map(text)
            .filter(|u| !u.is_empty())
            .collect()
    }

    fn other(&self) -> Vec<VCardEntry> {
        self.0
            .entries
            .iter()
            .filter(|e| {
                !matches!(
                    e.name,
                    VCardProperty::Version
                        | VCardProperty::N
                        | VCardProperty::Fn
                        | VCardProperty::Email
                        | VCardProperty::Tel
                        | VCardProperty::Nickname
                        | VCardProperty::Org
                        | VCardProperty::Title
                        | VCardProperty::Role
                        | VCardProperty::Adr
                        | VCardProperty::Url
                        | VCardProperty::Bday
                )
            })
            .cloned()
            .collect()
    }
}

pub fn decode(bytes: &[u8]) -> Result<Contact> {
    let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    let text = String::from_utf8_lossy(bytes);
    let card = VCard::parse(text.as_ref())
        .map(Card)
        .map_err(|_| VcardError::Other("Not a valid vCard".into()))?;
    Ok(Contact {
        id: String::new(),
        name: card.name()?,
        nicknames: card.nicknames(),
        email_addresses: card.emails(),
        birthday: card.birthday(),
        phone_numbers: card.telephones(),
        organizations: card.organizations(),
        titles: card.titles(),
        roles: card.roles(),
        postal_addresses: card.addresses(),
        urls: card.urls(),
        other: card.other(),
    })
}

fn entry(prop: VCardProperty, values: Vec<String>) -> VCardEntry {
    VCardEntry::new(prop).with_values(values.into_iter().map(VCardValue::Text).collect())
}

fn with_types(mut e: VCardEntry, types: impl IntoIterator<Item = String>) -> VCardEntry {
    let mut uniq: Vec<String> = Vec::new();
    for t in types {
        if !t.is_empty() {
            push_uniq(&mut uniq, t.to_lowercase());
        }
    }
    for t in uniq {
        e.add_param(VCardParameter::typ(VCardParameterValue::Text(t)));
    }
    e
}

/// The display form of a name, used when it has no full name.
fn formatted(n: &Name) -> String {
    let mut f = [&n.prefix, &n.given, &n.middle, &n.family]
        .iter()
        .map(|p| p.trim())
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    let suffix = n.suffix.trim();
    if !suffix.is_empty() {
        f.push_str(", ");
        f.push_str(suffix);
    }
    f
}

pub fn encode(c: &Contact) -> std::result::Result<String, String> {
    let mut entries: Vec<VCardEntry> = Vec::new();

    if let Some(b) = c.birthday {
        entries.push(
            VCardEntry::new(VCardProperty::Bday).with_value(VCardValue::PartialDateTime(
                PartialDateTime {
                    year: Some(b.year() as u16),
                    month: Some(b.month() as u8),
                    day: Some(b.day() as u8),
                    ..PartialDateTime::default()
                },
            )),
        );
    }

    let n = &c.name;
    entries.push(entry(
        VCardProperty::N,
        [&n.family, &n.given, &n.middle, &n.prefix, &n.suffix]
            .iter()
            .map(|p| p.trim().to_string())
            .collect(),
    ));
    let mut full_name = n.full.trim().to_string();
    if full_name.is_empty() {
        full_name = formatted(n);
    }
    entries.push(entry(VCardProperty::Fn, vec![full_name]));

    for e in &c.email_addresses {
        let address = e.address.trim();
        if address.is_empty() {
            return Err("EMAIL must have a value".into());
        }
        let types = e.preferred.then(|| "pref".to_string());
        entries.push(with_types(
            entry(VCardProperty::Email, vec![address.into()]),
            types,
        ));
    }

    for p in &c.phone_numbers {
        let number = p.number.trim();
        if number.is_empty() {
            return Err("TEL must have a value".into());
        }
        let types = p
            .kind
            .iter()
            .cloned()
            .chain(p.preferred.then(|| "pref".to_string()));
        entries.push(with_types(
            entry(VCardProperty::Tel, vec![number.into()]),
            types,
        ));
    }

    if !c.nicknames.is_empty() {
        entries.push(entry(VCardProperty::Nickname, c.nicknames.clone()));
    }

    if !c.organizations.is_empty() {
        entries.push(entry(VCardProperty::Org, c.organizations.clone()));
    }

    for t in &c.titles {
        entries.push(entry(VCardProperty::Title, vec![t.clone()]));
    }

    for r in &c.roles {
        entries.push(entry(VCardProperty::Role, vec![r.clone()]));
    }

    for a in &c.postal_addresses {
        let types = std::iter::once(a.id.clone()).chain(a.preferred.then(|| "pref".to_string()));
        let value = [
            &a.po_box,
            "",
            &a.street,
            &a.locality,
            &a.region,
            &a.postal_code,
            &a.country,
        ]
        .iter()
        .map(|p| p.to_string())
        .collect();
        entries.push(with_types(entry(VCardProperty::Adr, value), types));
    }

    for u in &c.urls {
        entries.push(entry(VCardProperty::Url, vec![u.clone()]));
    }

    entries.extend(c.other.iter().cloned());

    let mut out = String::new();
    VCard { entries }
        .write_to(&mut out, VCardVersion::V3_0)
        .map_err(|e| e.to_string())?;
    Ok(out.replace("\r\n", "\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn bob() -> Contact {
        Contact {
            id: "bob".into(),
            name: Name {
                full: "Bob Q Smith".into(),
                given: "Bob".into(),
                family: "Q Smith".into(),
                ..Name::default()
            },
            birthday: Some(date(1980, 2, 3)),
            email_addresses: vec![
                EmailAddress::new("b@x.org"),
                EmailAddress {
                    address: "c@x.org".into(),
                    preferred: true,
                },
            ],
            phone_numbers: vec![PhoneNumber {
                number: "0123".into(),
                kind: Some("cell".into()),
                preferred: false,
            }],
            nicknames: vec!["bobby".into(), "bo".into()],
            organizations: vec!["Acme".into()],
            titles: vec!["Engineer".into()],
            roles: vec!["Mentor".into()],
            postal_addresses: vec![PostalAddress {
                id: "home".into(),
                street: "1 A St".into(),
                postal_code: "AB1".into(),
                country: "UK".into(),
                ..PostalAddress::default()
            }],
            urls: vec!["http://x".into()],
            other: vec![],
        }
    }

    #[test]
    fn encodes_vcard_3() {
        let expected = "BEGIN:VCARD\nVERSION:3.0\nBDAY:1980-02-03\nN:Q Smith;Bob;;;\n\
            FN:Bob Q Smith\nEMAIL:b@x.org\nEMAIL;TYPE=pref:c@x.org\nTEL;TYPE=cell:0123\n\
            NICKNAME:bobby,bo\nORG:Acme\nTITLE:Engineer\nROLE:Mentor\nADR;TYPE=home:;;1 A St;;;AB1;UK\nURL:http://x\n\
            END:VCARD\n";
        assert_eq!(encode(&bob()).unwrap(), expected);
    }

    #[test]
    fn round_trips() {
        let contact = bob();
        let mut decoded = decode(encode(&contact).unwrap().as_bytes()).unwrap();
        decoded.id = contact.id.clone();
        assert_eq!(decoded, contact);
    }

    #[test]
    fn reads_cards_written_by_older_ppl_versions() {
        let card = "BEGIN:VCARD\nVERSION:3.0\nBDAY:19800203\nN:Q Smith;Bob;;;\n\
            FN:Bob Q Smith\nEMAIL;TYPE=pref:c@x.org\nTEL;TYPE=:123\n\
            NICKNAME:bobby;bo\nADR;TYPE=a1b2c3d,pref:;;1 A St;;;AB1;UK\nEND:VCARD\n";
        let c = decode(card.as_bytes()).unwrap();
        assert_eq!(c.birthday, Some(date(1980, 2, 3)));
        assert_eq!(c.nicknames, vec!["bobby", "bo"]);
        assert!(c.email_addresses[0].preferred);
        assert_eq!(c.phone_numbers[0].kind, None);
        assert_eq!(c.postal_addresses[0].id, "a1b2c3d");
        assert!(c.postal_addresses[0].preferred);
    }

    #[test]
    fn reads_vcard_2_1() {
        let card = "BEGIN:VCARD\r\nVERSION:2.1\r\nN;ENCODING=QUOTED-PRINTABLE;CHARSET=UTF-8:M=C3=BCller;J=C3=B6rg\r\n\
            FN;ENCODING=QUOTED-PRINTABLE;CHARSET=UTF-8:J=C3=B6rg M=C3=BCller\r\n\
            TEL;CELL;PREF:555\r\nEND:VCARD\r\n";
        let c = decode(card.as_bytes()).unwrap();
        assert_eq!(c.name.full, "Jörg Müller");
        assert_eq!(c.name.family, "Müller");
        assert_eq!(c.phone_numbers[0].kind.as_deref(), Some("cell"));
        assert!(c.phone_numbers[0].preferred);
    }

    #[test]
    fn folds_long_lines() {
        let mut c = bob();
        c.urls = vec![format!("http://{}", "a".repeat(140))];
        let out = encode(&c).unwrap();
        assert!(out.lines().all(|l| l.len() <= 75));
        let decoded = decode(out.as_bytes()).unwrap();
        assert_eq!(decoded.urls, c.urls);
    }

    #[test]
    fn keeps_unmanaged_properties() {
        let card = "BEGIN:VCARD\nVERSION:3.0\nPRODID:-//Apple Inc.//EN\nN:;Bob;;;\nFN:Bob\n\
            NOTE:met at the pub\nUID:abc-123\nCATEGORIES:friends\nX-ABUID:abc:ABPerson\n\
            PHOTO;ENCODING=b;TYPE=JPEG:/9j/4AAQ\nEND:VCARD\n";
        let out = encode(&decode(card.as_bytes()).unwrap()).unwrap();
        for line in [
            "PRODID:-//Apple Inc.//EN",
            "NOTE:met at the pub",
            "UID:abc-123",
            "CATEGORIES:friends",
            "X-ABUID:abc:ABPerson",
            "/9j/4AAQ",
        ] {
            assert!(out.contains(line), "{line} missing from:\n{out}");
        }
    }

    #[test]
    fn missing_n_is_invalid() {
        let card = "BEGIN:VCARD\nVERSION:3.0\nFN:Bob\nEND:VCARD\n";
        assert_eq!(
            decode(card.as_bytes()),
            Err(VcardError::Invalid("Missing mandatory N field".into()))
        );
    }

    #[test]
    fn hashes_unlabelled_addresses() {
        let card = "BEGIN:VCARD\nVERSION:3.0\nN:;Bob;;;\nADR:;;1 A St;;;;\nEND:VCARD\n";
        let contact = decode(card.as_bytes()).unwrap();
        assert_eq!(contact.postal_addresses[0].id.len(), 7);
    }
}
