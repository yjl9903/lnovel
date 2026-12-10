use aidoku::alloc::String;

// Accept a number only when the whole label denotes a numbered volume.
// Digits in edition names and subtitles can describe something else.
pub(super) fn number(label: &str) -> Option<f32> {
    let label = label.trim();
    let number = label
        .strip_suffix('卷')
        .map(str::trim)
        .map(|s| s.strip_prefix('第').unwrap_or(s).trim())
        .unwrap_or(label);
    decimal(number).or_else(|| {
        label
            .ends_with('卷')
            .then(|| chinese_integer(number))
            .flatten()
            .map(f32::from)
    })
}

fn decimal(s: &str) -> Option<f32> {
    let digits: String = s
        .chars()
        .map(|ch| match ch {
            '０'..='９' => char::from(b'0' + (ch as u32 - '０' as u32) as u8),
            '．' => '.',
            ch => ch,
        })
        .collect();
    let is_digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let (whole, decimal) = digits.split_once('.').unwrap_or((&digits, "0"));
    if is_digits(whole) && is_digits(decimal) {
        return digits.parse::<f32>().ok().filter(|n| n.is_finite());
    }
    None
}

fn chinese_integer(s: &str) -> Option<u16> {
    fn digit(s: &str) -> Option<u16> {
        ["零", "一", "二", "三", "四", "五", "六", "七", "八", "九"]
            .iter()
            .position(|&n| n == s)
            .map(|n| n as u16)
    }
    fn tens(s: &str) -> Option<u16> {
        let Some((hi, lo)) = s.split_once('十') else {
            return digit(s);
        };
        let hi = if hi.is_empty() { 1 } else { digit(hi)? };
        let lo = if lo.is_empty() { 0 } else { digit(lo)? };
        Some(hi * 10 + lo)
    }
    let Some((hi, lo)) = s.split_once('百') else {
        return tens(s);
    };
    let rest = match lo {
        "" => 0,
        s if s.starts_with('零') => digit(s.strip_prefix('零')?)?,
        s if s.contains('十') => tens(s)?,
        _ => return None,
    };
    Some(digit(hi)? * 100 + rest)
}
