//! Offline sample for exercising the public interface. All results are invented.
use yori_panel_api::{Component, Event, Field, Item, View, serve};

const FILTER: u16 = 7;
const APPLY: u16 = 1;
const CHECKS: [(u16, &str, &str); 3] = [
    (2, "Layout pass", "Three sizes matched"),
    (3, "Parser fail", "Expected 4, received 5"),
    (4, "Sorting pass", "Order preserved"),
];

fn main() -> std::io::Result<()> {
    let mut results = Results::default();
    serve(|event| results.update(event))
}

#[derive(Default)]
struct Results {
    filter: String,
    expanded: Option<u16>,
}

impl Results {
    fn update(&mut self, event: Event) -> Option<View> {
        match event {
            Event::Open { fields, state } => {
                if !state.is_empty() {
                    return None;
                }
                if !fields.is_empty() {
                    self.filter = filter(fields)?
                }
            }
            Event::Submit { fields, action } => {
                self.filter = filter(fields)?;
                self.expanded = (action != APPLY && self.expanded != Some(action)).then_some(action);
            }
            _ => return None,
        }
        Some(self.view())
    }

    fn view(&self) -> View {
        let query = self.filter.to_lowercase();
        let mut items = Vec::new();
        let mut detail = None;
        for (id, name, summary) in CHECKS {
            if !name.to_lowercase().contains(&query) {
                continue;
            }
            items.push(Item { id, label: name.into() });
            if self.expanded == Some(id) {
                detail = Some(summary)
            }
        }
        let mut components = vec![
            Component::Heading { label: "Test results".into() },
            Component::Text { label: format!("{} of {} sample checks", items.len(), CHECKS.len()) },
            Component::Input {
                id: FILTER,
                enter: None,
                label: "Filter".into(),
                multiline: false,
                value: self.filter.clone(),
            },
            Component::Actions { items: vec![Item { id: APPLY, label: "Apply filter".into() }] },
            Component::List { label: "Checks".into(), items },
        ];
        if let Some(label) = detail {
            components.push(Component::Text { label: label.into() })
        }
        View { components, state: String::new() }
    }
}

fn filter(fields: Vec<Field>) -> Option<String> {
    let [field]: [Field; 1] = fields.try_into().ok()?;
    (field.id == FILTER).then_some(field.value)
}

#[test]
fn filter_and_toggle_one_sample() {
    let mut results = Results::default();
    let submit = |action| Event::Submit { action, fields: vec![Field { id: FILTER, value: "parser".into() }] };
    let view = results.update(submit(APPLY)).unwrap();
    assert!(matches!(&view.components[4],Component::List{items,..} if items.len()==1&&items[0].id==3));
    assert_eq!(results.update(submit(3)).unwrap().components.len(), 6);
    assert_eq!(results.update(submit(3)).unwrap().components.len(), 5);
}
