pub(crate) struct Country {
	pub(crate) code: u16,
	pub(crate) national_prefix: &'static str,
	pub(crate) regions: &'static [Region],
	pub(crate) formats: &'static [Format],
}

pub(crate) struct Region {
	pub(crate) leading: Option<&'static str>,
	pub(crate) general: Desc,
	pub(crate) types: &'static [Desc],
}

pub(crate) type Desc = (&'static str, &'static [u8]);

pub(crate) struct Format {
	pub(crate) leading: Option<&'static str>,
	pub(crate) groups: &'static [(u8, u8)],
	pub(crate) format: &'static str,
}

const MAX_NATIONAL: usize = 17;

struct Number<'a> {
	country: &'static Country,
	national: &'a str,
}

fn parse(digits: &str) -> Option<Number<'_>> {
	let digits = digits.strip_prefix('+').unwrap_or(digits);
	// Calling codes never start with 0.
	if digits.starts_with('0') || !digits.bytes().all(|b| b.is_ascii_digit()) {
		return None;
	}
	let (country, national) = (1..=3.min(digits.len())).find_map(|n| {
		let code: u16 = digits[..n].parse().ok()?;
		let i = crate::phone_data::COUNTRIES.binary_search_by_key(&code, |c| c.code).ok()?;
		Some((&crate::phone_data::COUNTRIES[i], &digits[n..]))
	})?;
	let national = match national.strip_prefix(country.national_prefix) {
		Some(stripped)
			if !country.national_prefix.is_empty()
				&& !is_valid_national(country, national)
				&& is_valid_national(country, stripped) =>
		{
			stripped
		}
		_ => national,
	};
	(2..=MAX_NATIONAL).contains(&national.len()).then_some(Number { country, national })
}

pub fn format_international(digits: &str) -> Option<String> {
	let n = parse(digits)?;
	let mut out = format!("+{} ", n.country.code);
	let format = n.country.formats.iter().find_map(|f| {
		if let Some(leading) = f.leading
			&& Pattern::compile(leading).match_ends(n.national) & !1 == 0
		{
			return None;
		}
		let groups = split_groups(f.groups, n.national)?;
		Some((f, groups))
	});
	match format {
		Some((f, groups)) => {
			let mut chars = f.format.chars().peekable();
			while let Some(c) = chars.next() {
				match (c, chars.peek().and_then(|d| d.to_digit(10))) {
					('$', Some(g)) => {
						chars.next();
						out.push_str(groups.get(g as usize - 1).copied().unwrap_or(""));
					}
					_ => out.push(c),
				}
			}
		}
		None => out.push_str(n.national),
	}
	Some(out)
}

fn split_groups<'a>(groups: &[(u8, u8)], national: &'a str) -> Option<Vec<&'a str>> {
	fn go<'a>(groups: &[(u8, u8)], rest: &'a str, out: &mut Vec<&'a str>) -> bool {
		let Some(&(min, max)) = groups.first() else { return rest.is_empty() };
		for len in (min as usize..=(max as usize).min(rest.len())).rev() {
			out.push(&rest[..len]);
			if go(&groups[1..], &rest[len..], out) {
				return true;
			}
			out.pop();
		}
		false
	}
	let mut out = Vec::with_capacity(groups.len());
	go(groups, national, &mut out).then_some(out)
}

pub fn is_valid(digits: &str) -> bool {
	parse(digits).is_some_and(|n| is_valid_national(n.country, n.national))
}

pub fn valid_digits(digits: &str) -> Option<String> {
	let n = parse(digits)?;
	is_valid_national(n.country, n.national).then(|| format!("{}{}", n.country.code, n.national))
}

/// A number typed the local way, put in the user's own country: their calling
/// code in front, the trunk prefix taken off ("07700 900123" in the UK is
/// "447700900123"), as WA Web's search does with trimTrunkPrefix.
pub fn with_own_country(own_digits: &str, local: &str) -> Option<String> {
	let own = parse(own_digits)?;
	let national = match local.strip_prefix(own.country.national_prefix) {
		Some(rest) if !own.country.national_prefix.is_empty() => rest,
		_ => local,
	};
	Some(format!("{}{}", own.country.code, national))
}

/// Turns whatever someone typed in the Dialpad or Calls search box into
/// clean WhatsApp dialing digits, prepending the user's own calling code for
/// local numbers when `+` wasn't given.
pub fn normalize_for_dial(own_digits: &str, raw: &str) -> String {
	let trimmed = raw.trim();
	let digits: String = trimmed.chars().filter(|c| c.is_ascii_digit()).collect();
	if digits.is_empty() {
		return digits;
	}
	if trimmed.starts_with('+') {
		return valid_digits(&digits).unwrap_or(digits);
	}
	if let Some(own) = parse(own_digits) {
		let own_code = own.country.code.to_string();
		let has_trunk_zero = digits.starts_with('0')
			|| (!own.country.national_prefix.is_empty() && digits.starts_with(own.country.national_prefix));
		if let Some(candidate) = with_own_country(own_digits, &digits) {
			if has_trunk_zero {
				return valid_digits(&candidate).unwrap_or(candidate);
			}
			if !digits.starts_with(&own_code)
				&& let Some(valid) = valid_digits(&candidate)
			{
				return valid;
			}
		}
	}
	valid_digits(&digits).unwrap_or(digits)
}

fn is_valid_national(country: &Country, national: &str) -> bool {
	let regions = country.regions;
	let region = if regions.len() == 1 {
		Some(&regions[0])
	} else {
		regions.iter().find(|r| match r.leading {
			Some(leading) => Pattern::compile(leading).match_ends(national) & !1 != 0,
			None => is_valid_in(r, national),
		})
	};
	region.is_some_and(|r| is_valid_in(r, national))
}

fn is_valid_in(region: &Region, national: &str) -> bool {
	matches_desc(region.general, national) && region.types.iter().any(|&d| matches_desc(d, national))
}

fn matches_desc((pattern, lengths): Desc, national: &str) -> bool {
	(lengths.is_empty() || lengths.contains(&(national.len() as u8)))
		&& Pattern::compile(pattern).match_ends(national) != 0
}

struct Pattern(Vec<Vec<Node>>);

enum Node {
	Digit(u16),
	Group(Pattern),
	Repeat(Box<Node>, u8, u8),
}

impl Pattern {
	fn compile(src: &str) -> Pattern {
		let mut bytes = src.as_bytes();
		let p = Pattern::parse(&mut bytes);
		if bytes.is_empty() { p } else { Pattern(Vec::new()) }
	}

	fn parse(s: &mut &[u8]) -> Pattern {
		let mut alts = vec![Vec::new()];
		while let Some(&c) = s.first() {
			let atom = match c {
				b')' => break,
				b'|' => {
					*s = &s[1..];
					alts.push(Vec::new());
					continue;
				}
				b'0'..=b'9' => {
					*s = &s[1..];
					Node::Digit(1 << (c - b'0'))
				}
				b'\\' if s.get(1) == Some(&b'd') => {
					*s = &s[2..];
					Node::Digit(0x3ff)
				}
				b'[' => {
					let end = s.iter().position(|&b| b == b']').unwrap_or(s.len());
					let class = &s[1..end];
					*s = &s[(end + 1).min(s.len())..];
					let mut mask = 0u16;
					let mut i = 0;
					while i < class.len() {
						let lo = class[i].wrapping_sub(b'0');
						let hi = if class.get(i + 1) == Some(&b'-') && i + 2 < class.len() {
							i += 2;
							class[i].wrapping_sub(b'0')
						} else {
							lo
						};
						for d in lo..=hi.min(9) {
							mask |= 1 << d;
						}
						i += 1;
					}
					Node::Digit(mask)
				}
				b'(' => {
					*s = s.strip_prefix(b"(?:").unwrap_or(&s[1..]);
					let inner = Pattern::parse(s);
					*s = s.strip_prefix(b")").unwrap_or(&[]);
					Node::Group(inner)
				}
				_ => break,
			};
			let node = match s.first() {
				Some(b'?') => {
					*s = &s[1..];
					Node::Repeat(Box::new(atom), 0, 1)
				}
				Some(b'{') => {
					let end = s.iter().position(|&b| b == b'}').unwrap_or(s.len());
					let body = std::str::from_utf8(&s[1..end]).unwrap_or("");
					*s = &s[(end + 1).min(s.len())..];
					let (min, max) = body.split_once(',').unwrap_or((body, body));
					let min = min.parse().unwrap_or(0);
					Node::Repeat(Box::new(atom), min, max.parse().unwrap_or(min))
				}
				_ => atom,
			};
			alts.last_mut().unwrap().push(node);
		}
		Pattern(alts)
	}

	fn match_ends(&self, digits: &str) -> u32 {
		self.step(digits.as_bytes(), 1)
	}

	fn step(&self, input: &[u8], from: u32) -> u32 {
		self.0.iter().fold(0, |ends, seq| ends | seq.iter().fold(from, |at, node| node.step(input, at)))
	}
}

impl Node {
	fn step(&self, input: &[u8], from: u32) -> u32 {
		match self {
			Node::Digit(mask) => {
				let mut out = 0;
				for (i, &b) in input.iter().enumerate() {
					if from & (1 << i) != 0 && mask & (1 << (b - b'0')) != 0 {
						out |= 1 << (i + 1);
					}
				}
				out
			}
			Node::Group(p) => p.step(input, from),
			Node::Repeat(node, min, max) => {
				let mut at = from;
				for _ in 0..*min {
					at = node.step(input, at);
				}
				let mut ends = at;
				for _ in *min..*max {
					at = node.step(input, at);
					if at == 0 {
						break;
					}
					ends |= at;
				}
				ends
			}
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_local_number_takes_the_own_country_code() {
		assert_eq!(with_own_country("447911123456", "07700900123").as_deref(), Some("447700900123"));
		assert_eq!(with_own_country("919876543210", "98765").as_deref(), Some("9198765"));
		assert_eq!(with_own_country("", "123"), None);
		assert_eq!(normalize_for_dial("919999999999", "9876543210"), "919876543210");
		assert_eq!(normalize_for_dial("919999999999", "+44 7911 123456"), "447911123456");
		assert_eq!(normalize_for_dial("447911123456", "07700900123"), "447700900123");
	}

	#[test]
	fn formats_like_libphonenumber() {
		assert_eq!(format_international("16502530000").as_deref(), Some("+1 650-253-0000"));
		assert_eq!(format_international("+447911123456").as_deref(), Some("+44 7911 123456"));
		assert_eq!(format_international("919876543210").as_deref(), Some("+91 98765 43210"));
		assert_eq!(format_international("33612345678").as_deref(), Some("+33 6 12 34 56 78"));
		assert_eq!(format_international("4407911123456").as_deref(), Some("+44 7911 123456"));
		assert_eq!(format_international("999123"), None);
		assert_eq!(format_international(""), None);
	}

	#[test]
	fn validates_like_libphonenumber() {
		assert!(is_valid("+16502530000"));
		assert!(is_valid("447911123456"));
		assert!(!is_valid("10000000000"));
		assert!(!is_valid("2024"));
		assert!(!is_valid("12345678"));
		assert_eq!(valid_digits("+4407911123456").as_deref(), Some("447911123456"));
		assert_eq!(valid_digits("447911123456").as_deref(), Some("447911123456"));
		assert_eq!(valid_digits("4400"), None);
	}

	#[test]
	fn matcher_handles_the_pattern_subset() {
		let ends = |p: &str, s: &str| Pattern::compile(p).match_ends(s);
		assert_eq!(ends(r"\d{2}", "123"), 1 << 2);
		assert_eq!(ends(r"1[2-4]?5", "135"), 1 << 3);
		assert_eq!(ends(r"1(?:2|34)", "1345"), 1 << 3);
		assert_eq!(ends(r"\d{2,3}", "1234"), 1 << 2 | 1 << 3);
		assert_eq!(ends(r"[02-9]", "1"), 0);
		assert_eq!(ends(r"5+", "5"), 0, "unsupported syntax matches nothing");
	}
}
