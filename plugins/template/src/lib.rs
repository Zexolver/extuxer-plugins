//! The template plugin: copy this folder to start one of your own.
//!
//! It shows a word of your choice after your own name, and writes each message it sees to
//! the client's log. That's every part a plugin has: a manifest (with a setting the client
//! shows in its Extuxer settings), subscribing to events, answering one (`decorate_name`),
//! reading a setting, and logging.

use extuxer::{Plugin, Value, json};

extuxer::manifest!(
    r#"{
    "id": "template",
    "name": "Template",
    "version": "1.0.0",
    "author": "Zexolver",
    "description": "A word of your choice after your own name. A starting point for plugins.",
    "api": 1,
    "settings": [
        { "key": "word", "label": "Shown after your name", "kind": "text", "default": "✨" }
    ]
}"#
);

#[derive(Default)]
struct Template {
    /// Your own id, from `ready`.
    me: String,
}

impl Plugin for Template {
    fn start(&mut self) {
        extuxer::subscribe(&["ready", "message_create", "decorate_name"]);
    }

    fn event(&mut self, name: &str, data: &Value) -> Option<Value> {
        match name {
            "ready" => {
                self.me = data["me"].as_str().unwrap_or_default().to_owned();
                None
            }
            "message_create" => {
                let message = &data["message"];
                extuxer::log(3, &format!("message from {}: {}", message["author_id"], message["content"]));
                None
            }
            "decorate_name" if data["user_id"].as_str() == Some(self.me.as_str()) => {
                let word = extuxer::setting("word");
                let word = word.as_str().filter(|w| !w.is_empty())?;
                Some(json!({ "after": [{ "text": word, "hint": "Template plugin" }] }))
            }
            _ => None,
        }
    }
}

extuxer::export!(Template);
