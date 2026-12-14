//! Platform Indicators: shows whether people are on a phone or a computer, next to their
//! names (in messages, member lists and DMs), like the Vencord plugin of the same name.
//!
//! Fluxer tells clients only whether someone is on a phone (their presence's `mobile`); it
//! doesn't say whether a computer is the desktop app or a browser. So: 📱 for a phone, 🖥 for
//! a computer (desktop app or web), and nothing for people offline.

use std::collections::HashMap;

use extuxer::{Plugin, Value, json};

extuxer::manifest!(
    r#"{
    "id": "platform-indicators",
    "name": "Platform Indicators",
    "version": "1.0.0",
    "author": "Zexolver",
    "description": "Shows whether people are on a phone (📱) or a computer (🖥) next to their names.",
    "api": 1,
    "settings": [
        { "key": "messages", "label": "In messages", "kind": "bool", "default": true },
        { "key": "member_list", "label": "In member lists", "kind": "bool", "default": true },
        { "key": "dm_list", "label": "In the DM list", "kind": "bool", "default": true },
        { "key": "computers", "label": "Mark computers too (not just phones)", "kind": "bool", "default": true },
        { "key": "style", "label": "Look", "kind": "choice", "choices": ["emoji", "text"], "default": "emoji" }
    ]
}"#
);

/// What we know of someone: online at all, and on a phone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seen {
    pub online: bool,
    pub mobile: bool,
}

#[derive(Default)]
struct PlatformIndicators {
    people: HashMap<String, Seen>,
}

impl PlatformIndicators {
    fn presence(&mut self, p: &Value) {
        let Some(id) = p["user_id"].as_str() else { return };
        let online = matches!(p["status"].as_str(), Some("online" | "idle" | "dnd"));
        let mobile = p["mobile"].as_bool().unwrap_or(false);
        self.people.insert(id.to_owned(), Seen { online, mobile });
    }
}

/// The decoration for someone, as the settings say.
pub fn decoration(seen: Option<Seen>, computers: bool, text: bool) -> Option<Value> {
    let seen = seen.filter(|s| s.online)?;
    let (mark, hint) = match (seen.mobile, text) {
        (true, false) => ("📱", "On a phone"),
        (true, true) => ("[phone]", "On a phone"),
        (false, _) if !computers => return None,
        (false, false) => ("🖥", "On a computer (desktop app or web)"),
        (false, true) => ("[pc]", "On a computer (desktop app or web)"),
    };
    Some(json!({ "after": [{ "text": mark, "hint": hint }] }))
}

impl Plugin for PlatformIndicators {
    fn start(&mut self) {
        extuxer::subscribe(&["ready", "presence_update", "decorate_name"]);
    }

    fn event(&mut self, name: &str, data: &Value) -> Option<Value> {
        match name {
            "ready" => {
                for p in data["presences"].as_array().into_iter().flatten() {
                    self.presence(p);
                }
                None
            }
            "presence_update" => {
                self.presence(data);
                None
            }
            "decorate_name" => {
                let context = data["context"].as_str().unwrap_or("message");
                let key = match context {
                    "member_list" => "member_list",
                    "dm_list" => "dm_list",
                    _ => "messages",
                };
                if extuxer::setting(key) == Value::Bool(false) {
                    return None;
                }
                let computers = extuxer::setting("computers") != Value::Bool(false);
                let text = extuxer::setting("style").as_str() == Some("text");
                let seen = data["user_id"].as_str().and_then(|id| self.people.get(id)).copied();
                decoration(seen, computers, text)
            }
            _ => None,
        }
    }
}

extuxer::export!(PlatformIndicators);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phones_and_computers_get_their_marks_and_offline_people_none() {
        let on = |mobile| Some(Seen { online: true, mobile });
        assert_eq!(decoration(on(true), true, false).unwrap()["after"][0]["text"], "📱");
        assert_eq!(decoration(on(false), true, false).unwrap()["after"][0]["text"], "🖥");
        assert_eq!(decoration(on(false), false, false), None, "computers left unmarked when asked");
        assert_eq!(decoration(on(true), true, true).unwrap()["after"][0]["text"], "[phone]");
        assert_eq!(decoration(Some(Seen { online: false, mobile: true }), true, false), None);
        assert_eq!(decoration(None, true, false), None);
    }
}
