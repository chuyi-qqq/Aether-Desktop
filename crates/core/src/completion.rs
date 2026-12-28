//! Read the envelope only. No message text or tool arguments leave this function.
use crate::usage::moment;
use serde::{de::IgnoredAny, Deserialize};
use std::{
    collections::VecDeque,
    hash::{DefaultHasher, Hash, Hasher},
};

#[derive(Deserialize)]
struct Row<'a> {
    timestamp: serde_json::Value,
    #[serde(rename = "type")]
    kind: &'a str,
    #[serde(borrow)]
    payload: Payload<'a>,
}

#[derive(Deserialize)]
struct Payload<'a> {
    #[serde(rename = "type")]
    kind: &'a str,
    status: Option<&'a str>,
    error: Option<IgnoredAny>,
    turn_id: Option<&'a str>,
    root_turn_id: Option<&'a str>,
}

#[derive(Default)]
pub struct Recent(VecDeque<u64>);

impl Recent {
    pub fn accept(&mut self, line: &[u8], since: i64, now: i64) -> bool {
        if !line.windows(13).any(|s| s == b"task_complete" || s == b"turn_complete") {
            return false;
        }
        let Ok(row) = serde_json::from_slice::<Row>(line) else { return false };
        let p = row.payload;
        let Some(turn) = p.turn_id.filter(|s| !s.is_empty()) else { return false };
        if row.kind != "event_msg"
            || !matches!(p.kind, "task_complete" | "turn_complete")
            || p.error.is_some()
            || !matches!(p.status, None | Some("completed" | "success" | "succeeded"))
            || p.root_turn_id.is_some_and(|r| !r.is_empty() && r != turn)
            || !moment(&row.timestamp).is_some_and(|t| (since.max(now - 9)..=now + 1).contains(&t))
        {
            return false;
        }
        let mut hasher = DefaultHasher::new();
        turn.hash(&mut hasher);
        let tag = hasher.finish();
        if self.0.contains(&tag) {
            return false;
        }
        if self.0.len() >= 64 {
            self.0.pop_front();
        }
        self.0.push_back(tag);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_new_successful_root_events_once() {
        let mut seen = Recent::default();
        let good = r#"{"timestamp":"1970-01-01T00:01:40.300Z","type":"event_msg","payload":{"type":"task_complete","turn_id":"one","status":"completed","last_agent_message":"unused"}}"#;
        for line in [
            good.replace("event_msg", "response_item"),
            good.replace("completed", "failed"),
            good.replace("completed", "canceled"),
            good.replace("task_complete", "turn_aborted"),
            good.replace("\"status\":", "\"root_turn_id\":\"parent\",\"status\":"),
            good.replace("\"status\":", "\"error\":{},\"status\":"),
        ] {
            assert!(!seen.accept(line.as_bytes(), 95, 101));
        }
        assert!(!seen.accept(good.as_bytes(), 101, 102));
        assert!(!seen.accept(good.as_bytes(), 90, 115));
        assert!(seen.accept(good.as_bytes(), 95, 101));
        assert!(!seen.accept(good.as_bytes(), 95, 102));
        assert!(seen.accept(good.replace("task_complete", "turn_complete").replace("one", "two").as_bytes(), 95, 103));
    }
}
