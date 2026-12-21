//! A read-only panel. No actions, editors or private state.
use yori_panel_api::{Component, Event, View, serve};

fn main() -> std::io::Result<()> {
    serve(|event| match event {
        Event::Open { state, fields } if state.is_empty() && fields.is_empty() => {
            Some(View { components: vec![Component::Text { label: "Ready".into() }], state: String::new() })
        }
        _ => None,
    })
}
