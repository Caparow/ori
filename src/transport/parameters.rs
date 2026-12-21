use std::collections::HashMap;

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

fn encoded_data(value: &str) -> Option<&str> {
    let mut parts = value.split('\'');
    let charset = parts.next()?;
    parts.next()?;
    if charset.eq_ignore_ascii_case("utf-8") || charset.eq_ignore_ascii_case("us-ascii") {
        parts.next()
    } else {
        None
    }
}

fn valid_escapes(value: &str) -> bool {
    let mut decoded = Vec::with_capacity(value.len());
    let mut bytes = value.bytes();
    while let Some(b) = bytes.next() {
        if b == b'%' {
            let Some(hi) = bytes.next().and_then(|b| char::from(b).to_digit(16)) else {
                return false;
            };
            let Some(lo) = bytes.next().and_then(|b| char::from(b).to_digit(16)) else {
                return false;
            };
            decoded.push((hi * 16 + lo) as u8);
        } else {
            decoded.push(b);
        }
    }
    std::str::from_utf8(&decoded).is_ok()
}

// RFC 2231 permits splitting a UTF-8 sequence over several numbered parameters.
// Validate the assembled octets, preserving literal percent signs in plain pieces.
fn valid_encoding(name: &str, fields: &HashMap<String, String>) -> bool {
    if let Some(single) = fields.get(&format!("{name}*")) {
        return encoded_data(single).is_none_or(valid_escapes);
    }
    let mut joined = String::new();
    for i in 0..fields.len() {
        let key = format!("{name}*{i}");
        if let Some(plain) = fields.get(&key) {
            joined.push_str(&plain.replace('%', "%25"));
        } else if let Some(encoded) = fields.get(&format!("{key}*")) {
            if i == 0 {
                if let Some(data) = encoded_data(encoded) {
                    joined.push_str(data);
                }
            } else {
                joined.push_str(encoded);
            }
        } else {
            break;
        }
    }
    valid_escapes(&joined)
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
    for key in fields.keys() {
        if let Some((name, "0" | "0*" | "")) = key.split_once('*')
            && !name.is_empty()
            && !valid_encoding(name, &fields)
        {
            return None;
        }
    }
    Some(())
}
