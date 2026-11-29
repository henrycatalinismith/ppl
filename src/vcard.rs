//! Maps between ppl's contacts and vCard 4.0 (RFC 6350), using calcard for
//! the parsing and writing. Older vCard versions can still be read.

use calcard_next::common::PartialDateTime;
use calcard_next::vcard::{
    VCard, VCardEntry, VCardParameter, VCardParameterName, VCardParameterValue, VCardProperty,
    VCardValue, VCardValueType, VCardVersion,
};
use sha1::{Digest, Sha1};

use crate::entity::{Birthday, Contact, EmailAddress, Name, PhoneNumber, PostalAddress};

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

/// Types that vCard 3.0 allowed but vCard 4.0 removed.
const REMOVED_TYPES: [&str; 10] = [
    "internet", "x400", "msg", "bbs", "modem", "car", "isdn", "pcs", "dom", "intl",
];

const TEL_TYPES: [&str; 10] = [
    "home",
    "work",
    "text",
    "voice",
    "fax",
    "cell",
    "video",
    "pager",
    "textphone",
    "main-number",
];

const EMAIL_TYPES: [&str; 2] = ["home", "work"];

/// Converts TYPE values from any vCard version into ones that vCard 4.0
/// allows for a property. Removed types are dropped, Apple's `main` becomes
/// the registered `main-number`, and anything else unknown is kept as an
/// `x-` extension.
fn normalize_types(raw: impl IntoIterator<Item = String>, allowed: &[&str]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for t in raw {
        let t = t.trim().to_lowercase();
        let t = match t.as_str() {
            "" | "pref" => continue,
            "main" => "main-number".to_string(),
            t if REMOVED_TYPES.contains(&t) => continue,
            t if allowed.contains(&t) || t.starts_with("x-") => t.to_string(),
            t => {
                let name: String = t
                    .chars()
                    .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
                    .collect();
                format!("x-{}", name.trim_matches('-'))
            }
        };
        if t != "x-" {
            push_uniq(&mut out, t);
        }
    }
    out
}

pub fn tel_types(raw: &str) -> Vec<String> {
    normalize_types(raw.split(',').map(str::to_string), &TEL_TYPES)
}

/// Phone numbers are stored without whitespace.
pub fn normalize_number(number: &str) -> String {
    number.chars().filter(|c| !c.is_whitespace()).collect()
}

/// Whether a number can be written as a global `tel:` URI (RFC 3966).
fn is_global_number(number: &str) -> bool {
    number.strip_prefix('+').is_some_and(|rest| {
        rest.chars().any(|c| c.is_ascii_digit())
            && rest
                .chars()
                .all(|c| c.is_ascii_digit() || matches!(c, '-' | '.' | '(' | ')'))
    })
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

    /// Years before 1900 are treated as unknown, because some apps (such as
    /// Apple Contacts) use years like 1604 to mean "no year".
    fn birthday(&self) -> Option<Birthday> {
        let e = self.pick(VCardProperty::Bday)?;
        let dt = e.values.iter().find_map(|v| v.as_partial_date_time())?;
        let year = dt.year.filter(|y| *y >= 1900).map(|y| y as i32);
        Birthday::new(year, dt.month? as u32, dt.day? as u32)
    }

    /// FN is mandatory in vCard 4.0 and N is optional. In lenient mode, a
    /// missing FN is derived from N so that older cards can be migrated.
    fn name(&self, strict: bool) -> Result<Name> {
        let parts = self.pick(VCardProperty::N).map(texts).unwrap_or_default();
        let part = |i: usize| parts.get(i).cloned().unwrap_or_default();
        let full = match self.pick(VCardProperty::Fn) {
            Some(f) => text(f).trim().to_string(),
            None if strict => return Err(VcardError::Invalid("Missing mandatory FN field".into())),
            None => String::new(),
        };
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
                    types: normalize_types(types(e), &EMAIL_TYPES),
                })
            })
            .collect()
    }

    fn telephones(&self) -> Vec<PhoneNumber> {
        self.named(&VCardProperty::Tel)
            .filter_map(|e| {
                let value = text(e);
                let number = normalize_number(value.strip_prefix("tel:").unwrap_or(&value));
                if number.is_empty() {
                    return None;
                }
                Some(PhoneNumber {
                    number,
                    types: normalize_types(types(e), &TEL_TYPES),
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

    fn categories(&self) -> Vec<String> {
        let mut all: Vec<String> = Vec::new();
        for e in self.named(&VCardProperty::Categories) {
            for t in texts(e) {
                for c in t.split(',') {
                    let c = c.trim();
                    if !c.is_empty() {
                        push_uniq(&mut all, c.to_string());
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
                        | VCardProperty::Categories
                )
            })
            .cloned()
            .collect()
    }
}

pub fn decode(bytes: &[u8]) -> Result<Contact> {
    decode_with(bytes, true)
}

fn decode_with(bytes: &[u8], strict: bool) -> Result<Contact> {
    let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    let text = String::from_utf8_lossy(bytes);
    let card = VCard::parse(text.as_ref())
        .map(Card)
        .map_err(|_| VcardError::Other("Not a valid vCard".into()))?;
    Ok(Contact {
        id: String::new(),
        name: card.name(strict)?,
        nicknames: card.nicknames(),
        email_addresses: card.emails(),
        birthday: card.birthday(),
        phone_numbers: card.telephones(),
        organizations: card.organizations(),
        titles: card.titles(),
        roles: card.roles(),
        postal_addresses: card.addresses(),
        urls: card.urls(),
        categories: card.categories(),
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

fn with_pref(mut e: VCardEntry, preferred: bool) -> VCardEntry {
    if preferred {
        e.add_param(VCardParameter::pref(1u32));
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
                    year: b.year.map(|y| y as u16),
                    month: Some(b.month as u8),
                    day: Some(b.day as u8),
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
        entries.push(with_pref(
            with_types(
                entry(VCardProperty::Email, vec![address.into()]),
                normalize_types(e.types.clone(), &EMAIL_TYPES),
            ),
            e.preferred,
        ));
    }

    for p in &c.phone_numbers {
        let number = normalize_number(&p.number);
        if number.is_empty() {
            return Err("TEL must have a value".into());
        }
        // vCard 4.0 recommends tel: URIs, which need a global number. Other
        // numbers are written as text, which the spec also allows.
        let mut e = if is_global_number(&number) {
            entry(VCardProperty::Tel, vec![format!("tel:{number}")])
                .with_param(VCardParameter::value(VCardValueType::Uri))
        } else {
            entry(VCardProperty::Tel, vec![number])
        };
        e = with_types(e, normalize_types(p.types.clone(), &TEL_TYPES));
        entries.push(with_pref(e, p.preferred));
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
        // vCard 4.0 only defines home and work address types, so other IDs
        // aren't written and are replaced by a hash when the card is read.
        let types = is_address_type(&a.id).then(|| a.id.clone());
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
        entries.push(with_pref(
            with_types(entry(VCardProperty::Adr, value), types),
            a.preferred,
        ));
    }

    for u in &c.urls {
        entries.push(entry(VCardProperty::Url, vec![u.clone()]));
    }

    if !c.categories.is_empty() {
        entries.push(entry(VCardProperty::Categories, c.categories.clone()));
    }

    entries.extend(c.other.iter().cloned().map(binary_to_uri));

    let mut out = String::new();
    VCard { entries }
        .write_to(&mut out, VCardVersion::V4_0)
        .map_err(|e| e.to_string())?;
    Ok(out)
}

/// Turns inline binary data from older cards, such as a vCard 3.0 PHOTO,
/// into a `data:` URI. calcard can write these itself but escapes the comma
/// in the URI and keeps the old TYPE media parameter, neither of which is
/// valid vCard 4.0.
fn binary_to_uri(mut e: VCardEntry) -> VCardEntry {
    if !e.values.iter().any(|v| matches!(v, VCardValue::Binary(_))) {
        return e;
    }
    e.params.retain(|p| p.name != VCardParameterName::Type);
    e.values = e
        .values
        .into_iter()
        .map(|v| match v {
            VCardValue::Binary(mut b) => {
                if b.content_type.is_none() {
                    b.content_type = sniff_media_type(&b.data).map(str::to_string);
                }
                VCardValue::Text(VCardValue::Binary(b).into_uri().unwrap_or_default())
            }
            v => v,
        })
        .collect();
    e
}

/// Guesses the media type of untyped embedded data, so its `data:` URI isn't
/// read as the default `text/plain`.
fn sniff_media_type(data: &[u8]) -> Option<&'static str> {
    [
        (&b"\xFF\xD8\xFF"[..], "image/jpeg"),
        (b"\x89PNG", "image/png"),
        (b"GIF8", "image/gif"),
        (b"MM\x00\x2A", "image/tiff"),
        (b"II\x2A\x00", "image/tiff"),
    ]
    .into_iter()
    .find(|(magic, _)| data.starts_with(magic))
    .map(|(_, t)| t)
}

/// Whether `id` is an address ID that vCard 4.0 can store.
pub fn is_address_type(id: &str) -> bool {
    matches!(id, "home" | "work")
}

/// The result of upgrading a card to vCard 4.0.
#[derive(Debug, PartialEq)]
pub struct Migration {
    /// The upgraded card, or `None` if it was already up to date.
    pub encoded: Option<String>,
    /// Address IDs that vCard 4.0 can't store, with their new IDs.
    pub renamed_addresses: Vec<(String, String)>,
}

/// Rewrites a card of any version as vCard 4.0. Cards missing FN are
/// accepted and given one derived from N.
pub fn migrate(bytes: &[u8]) -> Result<Migration> {
    let before = decode_with(bytes, false)?;
    let encoded = encode(&before).map_err(VcardError::Other)?;
    let after = decode(encoded.as_bytes())?;
    let renamed_addresses = before
        .postal_addresses
        .iter()
        .zip(&after.postal_addresses)
        .filter(|(b, a)| b.id != a.id)
        .map(|(b, a)| (b.id.clone(), a.id.clone()))
        .collect();
    let changed = encoded.as_bytes() != bytes;
    Ok(Migration {
        encoded: changed.then_some(encoded),
        renamed_addresses,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bob() -> Contact {
        Contact {
            id: "bob".into(),
            name: Name {
                full: "Bob Q Smith".into(),
                given: "Bob".into(),
                family: "Q Smith".into(),
                ..Name::default()
            },
            birthday: Birthday::new(Some(1980), 2, 3),
            email_addresses: vec![
                EmailAddress::new("b@x.org"),
                EmailAddress {
                    address: "c@x.org".into(),
                    preferred: true,
                    types: vec!["home".into()],
                },
            ],
            phone_numbers: vec![PhoneNumber {
                number: "0123".into(),
                types: vec!["cell".into()],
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
            categories: vec!["friends".into(), "work".into()],
            other: vec![],
        }
    }

    #[test]
    fn encodes_vcard_4() {
        let expected = "BEGIN:VCARD\nVERSION:4.0\nBDAY:19800203\nN:Q Smith;Bob;;;\n\
            FN:Bob Q Smith\nEMAIL:b@x.org\nEMAIL;TYPE=home;PREF=1:c@x.org\nTEL;TYPE=cell:0123\n\
            NICKNAME:bobby,bo\nORG:Acme\nTITLE:Engineer\nROLE:Mentor\nADR;TYPE=home:;;1 A St;;;AB1;UK\nURL:http://x\n\
            CATEGORIES:friends,work\nEND:VCARD\n";
        assert_eq!(encode(&bob()).unwrap(), expected.replace('\n', "\r\n"));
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
        assert_eq!(c.birthday, Birthday::new(Some(1980), 2, 3));
        assert_eq!(c.nicknames, vec!["bobby", "bo"]);
        assert!(c.email_addresses[0].preferred);
        assert!(c.phone_numbers[0].types.is_empty());
        assert_eq!(c.postal_addresses[0].id, "a1b2c3d");
        assert!(c.postal_addresses[0].preferred);
    }

    #[test]
    fn merges_multiple_categories_lines() {
        let card = "BEGIN:VCARD\nVERSION:4.0\nFN:Bob\nN:;Bob;;;\n\
            CATEGORIES:friends, work\nCATEGORIES:work,climbing\nEND:VCARD\n";
        let c = decode(card.as_bytes()).unwrap();
        assert_eq!(c.categories, vec!["friends", "work", "climbing"]);
        assert!(c.other.is_empty());
    }

    #[test]
    fn reads_vcard_2_1() {
        let card = "BEGIN:VCARD\r\nVERSION:2.1\r\nN;ENCODING=QUOTED-PRINTABLE;CHARSET=UTF-8:M=C3=BCller;J=C3=B6rg\r\n\
            FN;ENCODING=QUOTED-PRINTABLE;CHARSET=UTF-8:J=C3=B6rg M=C3=BCller\r\n\
            TEL;CELL;PREF:555\r\nEND:VCARD\r\n";
        let c = decode(card.as_bytes()).unwrap();
        assert_eq!(c.name.full, "Jörg Müller");
        assert_eq!(c.name.family, "Müller");
        assert_eq!(c.phone_numbers[0].types, vec!["cell"]);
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
    fn missing_fn_is_invalid() {
        let card = "BEGIN:VCARD\nVERSION:4.0\nN:;Bob;;;\nEND:VCARD\n";
        assert_eq!(
            decode(card.as_bytes()),
            Err(VcardError::Invalid("Missing mandatory FN field".into()))
        );
    }

    #[test]
    fn n_is_optional() {
        let card = "BEGIN:VCARD\nVERSION:4.0\nFN:Bob\nEND:VCARD\n";
        let c = decode(card.as_bytes()).unwrap();
        assert_eq!(c.name.full, "Bob");
        assert_eq!(c.name.given, "");
    }

    #[test]
    fn yearless_birthdays() {
        let mut c = bob();
        c.birthday = Birthday::new(None, 2, 29);
        let out = encode(&c).unwrap();
        assert!(out.contains("BDAY:--0229\r\n"), "{out}");
        assert_eq!(decode(out.as_bytes()).unwrap().birthday, c.birthday);
        let apple = "BEGIN:VCARD\nVERSION:3.0\nFN:Bob\nBDAY:1604-02-03\nEND:VCARD\n";
        assert_eq!(
            decode(apple.as_bytes()).unwrap().birthday,
            Birthday::new(None, 2, 3)
        );
    }

    #[test]
    fn only_home_and_work_address_types_are_written() {
        let mut c = bob();
        c.postal_addresses[0].preferred = true;
        c.postal_addresses.push(PostalAddress {
            id: "holiday".into(),
            street: "2 B St".into(),
            ..PostalAddress::default()
        });
        let out = encode(&c).unwrap();
        assert!(out.contains("ADR;TYPE=home;PREF=1:"), "{out}");
        assert!(out.contains("ADR:;;2 B St;"), "{out}");
        assert!(!out.contains("holiday"), "{out}");
    }

    #[test]
    fn converts_apple_types() {
        let card = "BEGIN:VCARD\r\nVERSION:3.0\r\nFN:Bob\r\n\
            EMAIL;type=INTERNET;type=HOME;type=pref:b@x.org\r\n\
            TEL;type=CELL;type=VOICE;type=pref:+46 76 144 29 92\r\n\
            TEL;type=MAIN:0761 442 992\r\nTEL;type=iPhone:123\r\nEND:VCARD\r\n";
        let c = decode(card.as_bytes()).unwrap();
        assert_eq!(c.email_addresses[0].types, vec!["home"]);
        assert_eq!(c.phone_numbers[0].types, vec!["cell", "voice"]);
        assert_eq!(c.phone_numbers[0].number, "+46761442992");
        assert_eq!(c.phone_numbers[1].types, vec!["main-number"]);
        assert_eq!(c.phone_numbers[2].types, vec!["x-iphone"]);
        let out = encode(&c).unwrap();
        for line in [
            "EMAIL;TYPE=home;PREF=1:b@x.org\r\n",
            "TEL;VALUE=URI;TYPE=cell,voice;PREF=1:tel:+46761442992\r\n",
            "TEL;TYPE=main-number:0761442992\r\n",
            "TEL;TYPE=x-iphone:123\r\n",
        ] {
            assert!(out.contains(line), "{line:?} missing from:\n{out}");
        }
        assert_eq!(decode(out.as_bytes()).unwrap(), c);
    }

    #[test]
    fn migrates_older_cards() {
        let card = "BEGIN:VCARD\nVERSION:3.0\nN:Smith;Bob;;;\nEMAIL;TYPE=pref:b@x.org\n\
            ADR;TYPE=holiday:;;1 A St;;;;\nPHOTO;ENCODING=b;TYPE=JPEG:/9j/4AAQ\nEND:VCARD\n";
        let m = migrate(card.as_bytes()).unwrap();
        let out = m.encoded.unwrap();
        for line in [
            "VERSION:4.0",
            "FN:Bob Smith",
            "EMAIL;PREF=1:b@x.org",
            "PHOTO:data:image/jpeg;base64,/9j/4AAQ",
        ] {
            assert!(out.contains(line), "{line} missing from:\n{out}");
        }
        let tiff =
            "BEGIN:VCARD\nVERSION:3.0\nFN:Bob\nPHOTO;ENCODING=b:TU0AKgAKxEi87qv/\nEND:VCARD\n";
        let tiff = migrate(tiff.as_bytes()).unwrap().encoded.unwrap();
        assert!(
            tiff.contains("PHOTO:data:image/tiff;base64,TU0AKgAK"),
            "{tiff}"
        );
        assert_eq!(m.renamed_addresses.len(), 1);
        assert_eq!(m.renamed_addresses[0].0, "holiday");
        assert_eq!(
            migrate(out.as_bytes()).unwrap(),
            Migration {
                encoded: None,
                renamed_addresses: vec![],
            }
        );
    }

    #[test]
    fn hashes_unlabelled_addresses() {
        let card = "BEGIN:VCARD\nVERSION:4.0\nFN:Bob\nADR:;;1 A St;;;;\nEND:VCARD\n";
        let contact = decode(card.as_bytes()).unwrap();
        assert_eq!(contact.postal_addresses[0].id.len(), 7);
    }
}
