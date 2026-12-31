// Aether Desktop contributors, 2026-12-31. GPL-3.0-only.
//! Explicit local conversions. Unknown input belongs to the regular launcher.
use crate::{calc, color::Color, date::Date};

#[derive(Debug, PartialEq)]
pub enum Answer {
    Number(String),
    Quantity(String, &'static str),
    Day(Date),
    Interval(i64, Date),
    Colour(Color),
}

pub fn evaluate(query: &str, today: Date, comma: bool) -> Option<Answer> {
    let raw = query.trim();
    if raw.is_empty() || raw.len() > 1024 {
        return None;
    }
    let normalized;
    let q = if raw.chars().any(|c| ('！'..='～').contains(&c)) {
        normalized = raw
            .chars()
            .map(|c| match c {
                '！'..='～' => char::from_u32(c as u32 - 0xfee0).unwrap_or(c),
                _ => c,
            })
            .collect::<String>();
        normalized.trim()
    } else {
        raw
    };
    if q.starts_with('#') || q.get(..4).is_some_and(|s| s.eq_ignore_ascii_case("rgb(") || s.eq_ignore_ascii_case("hsl(")) {
        return colour(q).map(Answer::Colour);
    }
    if q.starts_with(['今', '明', '昨']) || q.get(..5).is_some_and(|s| s.eq_ignore_ascii_case("today")) || iso_prefix(q) {
        return calendar(q, today);
    }
    if q.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '+' | '-' | '.' | ',')) {
        if let Some((left, right)) = split_conversion(q) {
            return convert(left.trim(), right.trim(), comma);
        }
    }
    calc::eval(q, comma).map(|v| Answer::Number(calc::show(v)))
}

fn split_conversion(q: &str) -> Option<(&str, &str)> {
    ["转换为", "换算成", "转为", "转", "到", "→", "->", " to ", " in "].into_iter().find_map(|sep| q.rsplit_once(sep))
}

fn iso_prefix(q: &str) -> bool {
    q.get(..10).is_some_and(|p| p.bytes().enumerate().all(|(i, b)| if i == 4 || i == 7 { b == b'-' } else { b.is_ascii_digit() }))
}

fn day_start(q: &str, today: Date) -> Option<(Date, &str)> {
    for (name, n) in [("今天", 0), ("今日", 0), ("明天", 1), ("昨天", -1), ("today", 0)] {
        if let Some(rest) = q.strip_prefix(name) {
            return Some((today.add(n), rest.trim()));
        }
    }
    if !iso_prefix(q) {
        return None;
    }
    let d = Date::parse(q)?;
    (d.y >= 1).then_some((d, q[10..].trim()))
}

fn calendar(q: &str, today: Date) -> Option<Answer> {
    let q = q.to_ascii_lowercase();
    let (date, rest) = day_start(&q, today)?;
    if rest.is_empty() {
        return Some(Answer::Day(date));
    }
    for sep in ["到", "至", "->", "→", "to "] {
        if let Some(end) = rest.strip_prefix(sep) {
            let (end, tail) = day_start(end.trim(), today)?;
            return tail.is_empty().then_some(Answer::Interval(end.days() - date.days(), end));
        }
    }
    let (sign, rest) = if let Some(r) = rest.strip_prefix('+') { (1, r.trim()) } else { (-1, rest.strip_prefix('-')?.trim()) };
    let k = rest.find(|c: char| !c.is_ascii_digit())?;
    let n = rest[..k].parse::<i32>().ok().filter(|n| *n <= 3_660_000)? * sign;
    let result = match rest[k..].trim() {
        "天" | "日" | "d" | "day" | "days" => date.add(n as i64),
        "周" | "週" | "w" | "week" | "weeks" => date.add(7 * n as i64),
        "月" | "个月" | "個月" | "month" | "months" => date.add_months(n),
        "年" | "y" | "year" | "years" => date.add_months(12 * n),
        _ => return None,
    };
    (1..=9999).contains(&result.y).then_some(Answer::Day(result))
}

fn colour(q: &str) -> Option<Color> {
    if let Some(s) = q.strip_prefix('#') {
        if !s.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        return match s.len() {
            3 => Color::parse(&s.chars().flat_map(|c| [c, c]).collect::<String>()),
            6 => Color::parse(s),
            _ => None,
        };
    }
    let mut parts = q.get(4..)?.strip_suffix(')')?.split(',').map(str::trim);
    let (a, b, c) = (parts.next()?, parts.next()?, parts.next()?);
    if parts.next().is_some() {
        return None;
    }
    if q[..4].eq_ignore_ascii_case("rgb(") {
        let channel = |s: &str| s.parse::<u8>().ok().map(|n| n as f32 / 255.);
        return Some(Color { r: channel(a)?, g: channel(b)?, b: channel(c)?, a: 1. });
    }
    let percent = |s: &str| s.strip_suffix('%')?.parse::<f32>().ok().filter(|v| (0.0..=100.).contains(v)).map(|v| v / 100.);
    let hue = a.strip_suffix("deg").unwrap_or(a).parse::<f32>().ok().filter(|v| v.is_finite())?;
    Some(Color::from_hsl(hue, percent(b)?, percent(c)?))
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Length,
    Mass,
    Volume,
    Area,
    Time,
    Speed,
    Temp,
    Size,
    Rate,
}
struct Unit(Kind, &'static str, f64);
fn unit(s: &str) -> Option<Unit> {
    use Kind::*;
    // SI prefixes use 1000. Binary prefixes use 1024. Case distinguishes bits from bytes.
    let exact = match s {
        "bit" | "比特" => Unit(Size, "bit", 0.125),
        "B" | "字节" => Unit(Size, "B", 1.),
        "kB" | "KB" => Unit(Size, "kB", 1e3),
        "MB" => Unit(Size, "MB", 1e6),
        "GB" => Unit(Size, "GB", 1e9),
        "TB" => Unit(Size, "TB", 1e12),
        "KiB" => Unit(Size, "KiB", 1024.),
        "MiB" => Unit(Size, "MiB", 1048576.),
        "GiB" => Unit(Size, "GiB", 1073741824.),
        "TiB" => Unit(Size, "TiB", 1099511627776.),
        "bps" | "b/s" => Unit(Rate, "bps", 0.125),
        "kbps" | "Kbps" | "kb/s" => Unit(Rate, "kbps", 125.),
        "Mbps" | "mbps" | "Mb/s" => Unit(Rate, "Mbps", 125000.),
        "Gbps" | "gbps" | "Gb/s" => Unit(Rate, "Gbps", 125000000.),
        "B/s" => Unit(Rate, "B/s", 1.),
        "kB/s" | "KB/s" => Unit(Rate, "kB/s", 1e3),
        "MB/s" | "MBps" => Unit(Rate, "MB/s", 1e6),
        "GB/s" | "GBps" => Unit(Rate, "GB/s", 1e9),
        "KiB/s" => Unit(Rate, "KiB/s", 1024.),
        "MiB/s" => Unit(Rate, "MiB/s", 1048576.),
        "GiB/s" => Unit(Rate, "GiB/s", 1073741824.),
        _ => match s.to_ascii_lowercase().as_str() {
            "mm" | "毫米" => Unit(Length, "mm", 0.001),
            "cm" | "厘米" => Unit(Length, "cm", 0.01),
            "m" | "meter" | "meters" | "metre" | "metres" | "米" => Unit(Length, "m", 1.),
            "km" | "kilometer" | "kilometers" | "kilometre" | "kilometres" | "公里" | "千米" => Unit(Length, "km", 1000.),
            "in" | "inch" | "inches" | "英寸" => Unit(Length, "in", 0.0254),
            "ft" | "foot" | "feet" | "英尺" => Unit(Length, "ft", 0.3048),
            "mi" | "mile" | "miles" | "英里" => Unit(Length, "mi", 1609.344),
            "m2" | "m²" | "平方米" | "平米" => Unit(Area, "m²", 1.),
            "km2" | "km²" | "平方公里" => Unit(Area, "km²", 1e6),
            "ft2" | "ft²" | "平方英尺" => Unit(Area, "ft²", 0.09290304),
            "mg" | "毫克" => Unit(Mass, "mg", 0.001),
            "g" | "克" => Unit(Mass, "g", 1.),
            "kg" | "kilogram" | "kilograms" | "公斤" | "千克" => Unit(Mass, "kg", 1000.),
            "斤" | "市斤" => Unit(Mass, "市斤", 500.),
            "lb" | "lbs" | "pound" | "pounds" | "磅" => Unit(Mass, "lb", 453.59237),
            "oz" | "盎司" => Unit(Mass, "oz", 28.349523125),
            "l" | "升" => Unit(Volume, "L", 1.),
            "ml" | "毫升" => Unit(Volume, "mL", 0.001),
            "m³" | "m3" | "立方米" => Unit(Volume, "m³", 1000.),
            "ms" | "毫秒" => Unit(Time, "ms", 0.001),
            "s" | "sec" | "second" | "seconds" | "秒" | "秒钟" => Unit(Time, "s", 1.),
            "min" | "minute" | "minutes" | "分" | "分钟" => Unit(Time, "min", 60.),
            "h" | "hr" | "hour" | "hours" | "小时" => Unit(Time, "h", 3600.),
            "d" | "day" | "days" | "天" => Unit(Time, "d", 86400.),
            "km/h" | "kmh" | "公里/小时" => Unit(Speed, "km/h", 1.),
            "mph" | "英里/小时" => Unit(Speed, "mph", 1.609344),
            "m/s" | "米/秒" => Unit(Speed, "m/s", 3.6),
            "°c" | "c" | "℃" | "摄氏度" => Unit(Temp, "°C", 1.),
            "°f" | "f" | "℉" | "华氏度" => Unit(Temp, "°F", 1.),
            "k" | "开尔文" => Unit(Temp, "K", 1.),
            _ => return None,
        },
    };
    Some(exact)
}

fn convert(left: &str, right: &str, comma: bool) -> Option<Answer> {
    let k = left.find(|c: char| !c.is_ascii_digit() && !matches!(c, '.' | ',' | '-' | '+'))?;
    let raw = &left[..k];
    if raw.contains(',') && (!comma || raw.contains('.')) {
        return None;
    }
    let n = raw.replace(',', ".").parse::<f64>().ok().filter(|n| n.is_finite())?;
    let Unit(kind, from, a) = unit(left[k..].trim())?;
    let Unit(target, to, b) = unit(right)?;
    if kind != target {
        return None;
    }
    let value = if kind == Kind::Temp {
        let c = match from {
            "°F" => (n - 32.) / 1.8,
            "K" => n - 273.15,
            _ => n,
        };
        if c < -273.15 {
            return None;
        }
        match to {
            "°F" => c * 1.8 + 32.,
            "K" => c + 273.15,
            _ => c,
        }
    } else {
        n * (a / b)
    };
    if !value.is_finite() {
        return None;
    }
    let number = if value.abs() >= 1e14 || value != 0. && value.abs() < 1e-6 { format!("{value:.8e}") } else { calc::show(value) };
    Some(Answer::Quantity(number, to))
}

#[cfg(test)]
mod tests {
    use super::*;
    use Answer::*;

    fn run(q: &str) -> Option<Answer> {
        evaluate(q, Date::new(2026, 12, 31), false)
    }

    #[test]
    fn handles_common_units_and_chinese_input() {
        for (q, n, u) in [
            ("1.5 公里 转 米", "1500", "m"),
            ("２．５公斤转斤", "5", "市斤"),
            ("1 in to cm", "2.54", "cm"),
            ("1 ft in cm", "30.48", "cm"),
            ("10 m/s -> km/h", "36", "km/h"),
            ("2 小时 转 分钟", "120", "min"),
            ("1 m³ 转 L", "1000", "L"),
            ("1 ft² → 平米", "0.09290304", "m²"),
            ("-40℃转℉", "-40", "°F"),
            ("32 °F to °C", "0", "°C"),
            ("0 K to °C", "-273.15", "°C"),
        ] {
            assert_eq!(run(q), Some(Quantity(n.into(), u)), "{q}");
        }
        assert_eq!(evaluate("1,5 km to m", Date::default(), true), Some(Quantity("1500".into(), "m")));
    }

    #[test]
    fn bits_bytes_and_binary_prefixes_are_distinct() {
        for (q, n, u) in [
            ("100Mbps转MB/s", "12.5", "MB/s"),
            ("100 MBps to Mbps", "800", "Mbps"),
            ("1 Gbps → MB/s", "125", "MB/s"),
            ("1 MiB/s -> Mbps", "8.388608", "Mbps"),
            ("1 GB to MB", "1000", "MB"),
            ("1 GiB to MiB", "1024", "MiB"),
            ("1 B to bit", "8", "bit"),
        ] {
            assert_eq!(run(q), Some(Quantity(n.into(), u)), "{q}");
        }
    }

    #[test]
    fn years_months_and_leap_days_use_local_civil_dates() {
        for (q, y, m, d) in [
            ("今天＋３０天", 2027, 1, 30),
            ("明天-1周", 2026, 12, 25),
            ("2028-01-31 + 1 month", 2028, 2, 29),
            ("2028-02-29+1年", 2029, 2, 28),
            ("2028-03-01 - 1 day", 2028, 2, 29),
            ("today - 2 weeks", 2026, 12, 17),
        ] {
            assert_eq!(run(q), Some(Day(Date::new(y, m, d))), "{q}");
        }
        assert_eq!(run("2028-02-28 到 2028-03-01"), Some(Interval(2, Date::new(2028, 3, 1))));
        assert_eq!(run("明天→今天"), Some(Interval(-1, Date::new(2026, 12, 31))));
        assert_eq!(run("2027-01-01 to 2027-01-01"), Some(Interval(0, Date::new(2027, 1, 1))));
    }

    #[test]
    fn colours_allow_short_hex_and_full_width_punctuation() {
        for (q, c) in [("#F80", "#ff8800"), ("#ff00FF", "#ff00ff"), ("rgb（１２，３４，５６）", "#0c2238"), ("hsl(120,100%,50%)", "#00ff00"), ("HSL(-120deg,100%,50%)", "#0000ff")] {
            let Some(Colour(value)) = run(q) else { panic!("{q}") };
            assert_eq!(value.hex(), c);
        }
    }

    #[test]
    fn incomplete_incompatible_or_out_of_range_is_not_a_result() {
        for q in [
            "1 kg to km",
            "1 GB to MB/s",
            "1,2 km to m",
            "-1K转°F",
            "20zz to m",
            "1m to km extra",
            "#ggg",
            "##112233",
            "#8888",
            "#ffffff00",
            "rgb(1,2,3,4)",
            "rgb(256,0,0)",
            "hsl(0,101%,0%)",
            "hsl(NaN,0%,1%)",
            "hsl(0,50,50)",
            "2027-02-29",
            "2027-01-01x",
            "2027-01-31到2028-02-30",
            "today+9999999999 days",
            "9999-12-31+1天",
            "0001-01-01-1天",
            "2028-02-01到",
            "timer 5",
            "2+",
            "1/0",
        ] {
            assert_eq!(run(q), None, "{q}");
        }
        assert_eq!(run(&"3+".repeat(10000)), None);
    }
}
