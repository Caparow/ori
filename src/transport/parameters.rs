use std::collections::{BTreeMap, HashMap};

fn token(input: &str) -> (&str, &str) {
    let n = input
        .bytes()
        .take_while(|c| c.is_ascii_graphic() && !b"()<>@,;:\\\"/[]?=".contains(c))
        .count();
    input.split_at(n)
}

fn value(input: &str, allow_empty: bool) -> Option<(String, &str)> {
    let Some(quoted) = input.strip_prefix('"') else {
        let (word, rest) = token(input);
        return (!word.is_empty() || allow_empty && (rest.is_empty() || rest.starts_with(';')))
            .then(|| (word.to_owned(), rest));
    };
    let mut chars = quoted.chars();
    let mut result = String::new();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some((result, chars.as_str())),
            '\\' => result.push(chars.next()?),
            _ => result.push(c),
        }
    }
    None
}

fn encoded_data(value: &str) -> Option<(bool, &str)> {
    let mut parts = value.splitn(3, '\'');
    let charset = parts.next()?;
    parts.next()?;
    let ascii = charset.eq_ignore_ascii_case("us-ascii");
    let data = parts.next()?;
    (ascii || charset.eq_ignore_ascii_case("utf-8")).then_some((ascii, data))
}

fn decode(value: &str, decoded: &mut Vec<u8>) -> Option<()> {
    let mut bytes = value.bytes();
    while let Some(b) = bytes.next() {
        if b == b'%' {
            let hi = char::from(bytes.next()?).to_digit(16)?;
            let lo = char::from(bytes.next()?).to_digit(16)?;
            decoded.push((hi * 16 + lo) as u8);
        } else {
            decoded.push(b);
        }
    }
    Some(())
}

fn valid_text(decoded: &[u8], ascii: bool) -> Option<()> {
    if ascii {
        decoded.is_ascii().then_some(())
    } else {
        std::str::from_utf8(decoded).ok().map(|_| ())
    }
}

// RFC 2231 permits splitting a UTF-8 sequence over several numbered parameters.
// Validate the assembled octets, preserving literal percent signs in plain pieces.
fn continuations(parts: BTreeMap<(usize, bool), &str>) -> Option<()> {
    let mut joined = Vec::new();
    let mut ascii = false;
    let mut previous = 0usize;
    for ((index, encoded), value) in parts {
        if index > previous.saturating_add(1) {
            valid_text(&joined, ascii)?;
            joined.clear();
        }
        if encoded && index == 0 {
            let Some((us_ascii, data)) = encoded_data(value) else {
                return Some(());
            };
            ascii = us_ascii;
            decode(data, &mut joined)?;
        } else if encoded {
            decode(value, &mut joined)?;
        } else {
            joined.extend_from_slice(value.as_bytes());
        }
        previous = index;
    }
    valid_text(&joined, ascii)
}

pub(super) fn validate(mut rest: &str) -> Option<()> {
    let mut fields = HashMap::new();
    while !rest.trim_start().is_empty() {
        let (key, suffix) = token(rest.trim_start());
        if key.is_empty() {
            return None;
        }
        let input = suffix.strip_prefix('=')?.trim_start();
        let (data, suffix) = value(input, key.ends_with('*'))?;
        if fields.insert(key.to_ascii_lowercase(), data).is_some() {
            return None;
        }
        let suffix = suffix.trim_start();
        if suffix.is_empty() {
            break;
        }
        rest = suffix.strip_prefix(';')?;
    }
    let mut groups = HashMap::new();
    for (key, value) in &fields {
        let Some((name, part)) = key.split_once('*') else {
            continue;
        };
        if part.is_empty() {
            if let Some((ascii, data)) = encoded_data(value) {
                let mut bytes = Vec::new();
                decode(data, &mut bytes)?;
                valid_text(&bytes, ascii)?;
            }
        } else if let Ok(index) = part.strip_suffix('*').unwrap_or(part).parse::<usize>() {
            let parts = groups.entry(name).or_insert_with(BTreeMap::new);
            parts.insert((index, part.ends_with('*')), value.as_str());
        }
    }
    for parts in groups.into_values() {
        continuations(parts)?;
    }
    Some(())
}
