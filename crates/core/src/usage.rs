// Modified by Aether Desktop contributors on 2026-12-27, based on Smooth 0.6.0.
//! Parse supported quota snapshots without retaining account details.
use crate::config::{Ai, Number, Seat};
use crate::date::{Date, DAY};
use serde_json::Value;

#[derive(Clone, Debug, PartialEq)]
pub struct Window {
    /// What is limited, when it is not simply everything: a model, a feature.
    pub label: String,
    /// Per cent.
    pub used: f32,
    /// Unix seconds; 0 when nobody said.
    pub resets_at: i64,
    pub length: i64,
}

/// One account somewhere.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    /// Stays the same from one reading to the next, whoever did the reading.
    pub id: String,
    pub name: String,
    /// Whose service it is; may be the same as the name.
    pub maker: String,
    pub windows: Vec<Window>,
    /// When the numbers were written, Unix seconds.
    pub seen: i64,
    pub balance: Option<String>,
}

/// Something worth telling.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turn {
    NearlyOut,
    Fresh,
}
const NEARLY: f32 = 90.0;

/// What happened between two readings of the same limit, in per cent.
pub fn turn(was: f32, is: f32) -> Option<Turn> {
    match (was >= NEARLY, is >= NEARLY) {
        (false, true) => Some(Turn::NearlyOut),
        (true, false) if is < was / 2.0 => Some(Turn::Fresh),
        _ => None,
    }
}

impl Window {
    pub fn expired(&self, now: i64) -> bool {
        self.resets_at > 0 && now >= self.resets_at
    }
    /// How much of its time has gone by, 0–1.
    pub fn gone(&self, now: i64) -> Option<f32> {
        let left = self.resets_at - now;
        (self.length > 0 && left > 0 && left <= self.length).then_some(1.0 - left as f32 / self.length as f32)
    }
}

impl Plan {
    /// The one number that stands for the whole plan.
    pub fn main(&self, which: Number, now: i64) -> Option<Window> {
        // A limit on everything says more than one on a single model.
        let whole: Vec<_> = self.windows.iter().filter(|w| w.label.is_empty()).collect();
        let from = if whole.is_empty() { self.windows.iter().collect() } else { whole };
        let from = from.into_iter().filter(|w| !w.expired(now)).cloned();
        match which {
            Number::Fullest => from.max_by(|a, b| a.used.total_cmp(&b.used)),
            Number::Session => from.min_by_key(|w| w.length),
            Number::Week => from.min_by_key(|w| (w.length - 7 * DAY).abs()),
        }
    }
}

/// Where each account is shown. Unless told otherwise, the first account of each of the first three
/// services is on the bar.
pub fn seats(cfg: &Ai, plans: &[Plan]) -> Vec<Seat> {
    let mut makers: Vec<&str> = vec![];
    plans
        .iter()
        .map(|p| {
            let first = !makers.contains(&p.maker.as_str());
            if first {
                makers.push(&p.maker);
            }
            cfg.accounts.get(&p.id).copied().unwrap_or(if first && makers.len() <= 3 { Seat::Bar } else { Seat::Panel })
        })
        .collect()
}

/// Whole seconds, within reason: what is read may be anything.
fn secs(n: f64) -> i64 {
    n.clamp(0.0, 1e11) as i64
}
/// A moment as Unix seconds, or written out: `2026-12-26T17:50:51.000Z`.
pub(crate) fn moment(v: &Value) -> Option<i64> {
    if let Some(n) = v.as_f64() {
        // Some count in thousandths.
        return Some(secs(if n > 1e11 { n / 1000.0 } else { n }));
    }
    let s = v.as_str()?;
    let day = Date::parse(s.get(..10)?)?;
    let part = |r: std::ops::Range<usize>| s.get(r).and_then(|x| x.parse::<i64>().ok());
    let mut t = day.days() * DAY;
    if s.len() > 10 {
        t += part(11..13)? * 3600 + part(14..16)? * 60 + part(17..19).unwrap_or(0);
    }
    // `+02:00` at the end.
    let zone = s.len().checked_sub(6).and_then(|i| s.get(i..)).filter(|z| s.len() > 19 && z.starts_with(['+', '-']) && z.as_bytes()[3] == b':');
    if let Some(z) = zone {
        let away = z.get(1..3)?.parse::<i64>().ok()? * 3600 + z.get(4..6)?.parse::<i64>().ok()? * 60;
        t -= if z.starts_with('-') { -away } else { away };
    }
    Some(t)
}

/// The documented App Server rate limit reply. Ignore identity, activity and token usage.
pub fn codex(v: &Value, seen: i64) -> Option<Plan> {
    let data = v.get("result").unwrap_or(v);
    let limits = data.pointer("/rateLimitsByLimitId/codex").or_else(|| data.get("rateLimits"))?;
    if limits.get("limitId").and_then(Value::as_str).is_some_and(|s| s != "codex") {
        return None;
    }
    let mut windows = vec![];
    for key in ["primary", "secondary"] {
        let Some(w) = limits.get(key) else { continue };
        let Some(value) = w.get("usedPercent").and_then(Value::as_f64).filter(|v| (0.0..=100.0).contains(v)) else { continue };
        let mins = w.get("windowDurationMins").and_then(Value::as_i64).unwrap_or(0).clamp(0, 525600);
        let label = match mins {
            0 => {
                if key == "primary" {
                    "主窗口".into()
                } else {
                    "次窗口".into()
                }
            }
            10080 => "每周".into(),
            n if n % 1440 == 0 => format!("{} 天", n / 1440),
            n if n % 60 == 0 => format!("{} 小时", n / 60),
            n => format!("{n} 分钟"),
        };
        let resets_at = w.get("resetsAt").and_then(moment).unwrap_or(0);
        windows.push(Window { label, used: value as f32, resets_at, length: mins * 60 });
    }
    (!windows.is_empty()).then(|| Plan { id: "codex".into(), name: "Codex".into(), maker: "Codex".into(), windows, seen, balance: None })
}

/// Read only the quota buckets in the official standalone "usage" command.
pub fn antigravity(v: &Value, seen: i64) -> Option<Plan> {
    if v.get("status").and_then(Value::as_str).is_some_and(|s| !s.eq_ignore_ascii_case("success")) {
        return None;
    }
    if v.pointer("/command/name").and_then(Value::as_str).is_some_and(|s| !matches!(s, "usage" | "/usage" | "quota" | "/quota")) {
        return None;
    }
    let data = v.pointer("/command/data").or_else(|| v.get("data")).unwrap_or(v);
    let groups = data.get("groups")?.as_array()?;
    let mut windows = vec![];
    for group in groups.iter().take(10) {
        let name = group.get("name").and_then(Value::as_str).unwrap_or("模型组").chars().filter(|c| !c.is_control()).take(32).collect::<String>();
        let Some(buckets) = group.get("buckets").and_then(Value::as_array) else { continue };
        for b in buckets.iter().take(6) {
            let Some(frac) = b.get("remaining_fraction").or_else(|| b.get("remainingFraction")).and_then(Value::as_f64).filter(|v| (0.0..=1.0).contains(v)) else { continue };
            let id = b.get("id").or_else(|| b.get("kind")).and_then(Value::as_str).unwrap_or("");
            let (label, length) = if id.ends_with("weekly") {
                ("每周", 7 * DAY)
            } else if id.ends_with("5h") {
                ("5 小时", 5 * 3600)
            } else {
                ("额度", 0)
            };
            let resets_at = b.get("reset_time").or_else(|| b.get("resetTime")).and_then(moment).unwrap_or(0);
            windows.push(Window { label: format!("{name} · {label}"), used: ((1.0 - frac) * 100.0) as f32, resets_at, length });
        }
    }
    (!windows.is_empty()).then(|| Plan { id: "antigravity".into(), name: "Antigravity".into(), maker: "Antigravity".into(), windows, seen, balance: None })
}

/// This is an API wallet. It has a currency, never a percentage.
pub fn deepseek(v: &Value, seen: i64) -> Option<Plan> {
    let mut amounts = vec![];
    for row in v.get("balance_infos")?.as_array()?.iter().take(3) {
        let Some(currency @ ("CNY" | "USD")) = row.get("currency").and_then(Value::as_str) else { continue };
        let Some(amount) = row.get("total_balance").and_then(Value::as_str) else { continue };
        if amount.len() <= 30 && amount.parse::<f64>().is_ok_and(f64::is_finite) && amount.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | '-')) {
            amounts.push(format!("{currency} {amount}"));
        }
    }
    (!amounts.is_empty()).then(|| Plan { id: "deepseek".into(), name: "DSH".into(), maker: "DeepSeek".into(), windows: vec![], seen, balance: Some(amounts.join("  ·  ")) })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn reads_codex_plan_only() {
        let v = json!({"result":{"rateLimitsByLimitId":{"codex":{"primary":{"usedPercent":27.5,"windowDurationMins":300,"resetsAt":200},"secondary":{"usedPercent":7,"windowDurationMins":10080}}},"rateLimits":{"limitId":"other","primary":{"usedPercent":92}}}});
        let p = codex(&v, 10).unwrap();
        assert_eq!(p.windows.len(), 2);
        assert_eq!(p.main(Number::Fullest, 100).unwrap().used, 27.5);
        assert_eq!(p.main(Number::Fullest, 201).unwrap().used, 7.0);
        assert_eq!(p.windows[0].label, "5 小时");
        assert!(codex(&json!({"rateLimits":{"primary":{"usedPercent":101}}}), 0).is_none());
        assert!(codex(&json!({"rateLimits":{"limitId":"other","primary":{"usedPercent":12}}}), 0).is_none());
    }
    #[test]
    fn agy_group_remaining_and_reset() {
        let v = json!({"status":"SUCCESS","command":{"name":"usage","data":{"groups":[{"name":"Gemini","buckets":[{"id":"gemini-weekly","remaining_fraction":0.75,"reset_time":"2026-12-26T03:09:02Z"},{"id":"gemini-5h","remaining_fraction":0.2},{"remaining_fraction":null}]}]}}});
        let p = antigravity(&v, 0).unwrap();
        assert_eq!(p.windows.len(), 2);
        assert_eq!(p.windows[0].used, 25.0);
        assert!(p.windows[0].resets_at > 1_700_000_000);
        assert_eq!(p.windows[1].used, 80.0);
        assert_eq!(p.windows[1].length, 18000);
        assert!(antigravity(&json!({"groups":[{"buckets":[{"remaining_fraction":-0.1}]}]}), 0).is_none());
    }
    #[test]
    fn no_spurious_balance_or_percentage() {
        let v = json!({"balance_infos":[{"currency":"CNY","total_balance":"3.50"}]});
        let p = deepseek(&v, 0).unwrap();
        assert!(p.windows.is_empty());
        assert_eq!(p.balance.as_deref(), Some("CNY 3.50"));
        assert!(deepseek(&json!({"balance_infos":[{"currency":"CNY","total_balance":"NaN"}]}), 0).is_none());
        assert_eq!(turn(34.0, 96.0), Some(Turn::NearlyOut));
        assert_eq!(turn(93.0, 10.0), Some(Turn::Fresh));
    }
}
