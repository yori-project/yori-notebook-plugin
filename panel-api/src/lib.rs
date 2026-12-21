//! Native panel API 4. The application owns all rendering and authority.
pub mod object;

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Action {
    Open {},
    Submit { id: u16 },
    Move { item: u16, column: u16 },
    Selection { text: String },
    Project { name: String },
}
fn valid_board(lists: &[List], selected: u16) -> bool {
    let mut ids = BTreeSet::new();
    (1..=3).contains(&lists.len())
        && lists.iter().all(|l| l.id != 0 && ids.insert(l.id) && label(&l.label))
        && (selected == 0 || lists.iter().any(|l| l.items.iter().any(|i| i.id == selected)))
}

impl View {
    pub fn can_move(&self, item: u16, column: u16) -> bool {
        self.components.iter().any(|c| matches!(c,Component::Board{lists,..} if lists.iter().any(|l|l.id==column) && lists.iter().any(|l|l.id!=column && l.items.iter().any(|i|i.id==item))))
    }
}
use std::io::{self, BufRead, Read, Write};

pub const API: u8 = 4;
const MAX_LINE: usize = 2 * 1024 * 1024;
const MAX_FIELDS: usize = 8;

pub enum Event {
    Open { state: String, fields: Vec<Field> },
    Submit { action: u16, fields: Vec<Field> },
    Move { item: u16, column: u16, fields: Vec<Field> },
    Selection { text: String, fields: Vec<Field> },
    Project { name: String, fields: Vec<Field> },
}

#[derive(Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Field {
    pub id: u16,
    pub value: String,
}

#[derive(Serialize)]
pub struct View {
    pub components: Vec<Component>,
    pub state: String,
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Component {
    Section {
        label: String,
        items: Vec<Item>,
    },
    Heading {
        label: String,
    },
    Text {
        label: String,
    },
    Input {
        #[serde(skip_serializing_if = "Option::is_none")]
        enter: Option<u16>,
        id: u16,
        label: String,
        multiline: bool,
        value: String,
    },
    Actions {
        items: Vec<Item>,
    },
    List {
        label: String,
        items: Vec<Item>,
    },
    Board {
        selected: u16,
        lists: Vec<List>,
    },
    Columns {
        lists: Vec<List>,
    },
}

#[derive(Serialize)]
pub struct List {
    pub id: u16,
    pub label: String,
    pub items: Vec<Item>,
}
#[derive(Serialize)]
pub struct Item {
    pub id: u16,
    pub label: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    api: u8,
    turn: u64,
    action: Action,
    #[serde(deserialize_with = "object::objects")]
    fields: Vec<Field>,
    state: String,
}

#[derive(Serialize)]
struct Reply<'a> {
    api: u8,
    turn: u64,
    #[serde(flatten)]
    view: &'a View,
}

/// One ordered exchange per action. Invalid requests and invalid guest
/// views close the instance without emitting a partial reply.
pub fn serve(mut update: impl FnMut(Event) -> Option<View>) -> io::Result<()> {
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    let mut previous = None;
    for turn in 0..=u64::MAX {
        let mut line = Vec::new();
        if input.by_ref().take(MAX_LINE as u64 + 1).read_until(b'\n', &mut line)? == 0 {
            return Ok(());
        }
        if line.pop() != Some(b'\n') {
            return Err(invalid());
        }
        let event = parse(&line, turn, previous.as_ref())?;
        let view = update(event).ok_or_else(invalid)?;
        if !view.valid() {
            return Err(invalid());
        }
        let mut bytes = serde_json::to_vec(&Reply { api: API, turn, view: &view })?;
        if bytes.len() > MAX_LINE {
            return Err(invalid());
        }
        bytes.push(b'\n');
        output.write_all(&bytes)?;
        output.flush()?;
        previous = Some(view);
    }
    Err(invalid())
}

fn parse(line: &[u8], turn: u64, previous: Option<&View>) -> io::Result<Event> {
    let Request { api, turn: seen, action, fields, state } = object::parse(line)?;
    if api != API || seen != turn || !valid_state(&state) {
        return Err(invalid());
    }
    let Some(view) = previous else {
        if !matches!(action, Action::Open {}) || !valid_open(&fields) {
            return Err(invalid());
        }
        return Ok(Event::Open { state, fields });
    };
    if !state.is_empty() || !view.fields_match(&fields) {
        return Err(invalid());
    }
    match action {
        Action::Submit { id } if view.actions().any(|a| a.id == id) => Ok(Event::Submit { action: id, fields }),
        Action::Move { item, column } if view.can_move(item, column) => Ok(Event::Move { item, column, fields }),
        Action::Selection { text } if valid_value(&text, true) && !text.is_empty() => {
            Ok(Event::Selection { text, fields })
        }
        Action::Project { name } if label(&name) => Ok(Event::Project { name, fields }),
        _ => Err(invalid()),
    }
}

fn valid_open(fields: &[Field]) -> bool {
    let mut ids = BTreeSet::new();
    fields.len() <= MAX_FIELDS && fields.iter().all(|f| f.id > 0 && ids.insert(f.id) && valid_value(&f.value, true))
}

impl View {
    fn actions(&self) -> impl Iterator<Item = &Item> {
        self.components.iter().flat_map(|component| {
            let (items, lists): (&[Item], &[List]) = match component {
                Component::Section { items, .. } | Component::Actions { items } | Component::List { items, .. } => {
                    (items, &[])
                }
                Component::Columns { lists } | Component::Board { lists, .. } => (&[], lists),
                _ => (&[], &[]),
            };
            items.iter().chain(lists.iter().flat_map(|l| &l.items))
        })
    }

    fn inputs(&self) -> impl Iterator<Item = (u16, bool)> {
        self.components.iter().filter_map(|c| match c {
            Component::Input { id, multiline, .. } => Some((*id, *multiline)),
            _ => None,
        })
    }

    #[cfg(test)]
    fn accepts(&self, action: u16, fields: &[Field]) -> bool {
        self.actions().any(|a| a.id == action) && self.fields_match(fields)
    }
    fn fields_match(&self, fields: &[Field]) -> bool {
        self.inputs().count() == fields.len()
            && self.inputs().zip(fields).all(|((id, multi), f)| id == f.id && valid_value(&f.value, multi))
    }

    fn valid_binding(&self, index: usize, component: &Component) -> bool {
        let Component::Input { enter: Some(id), multiline, .. } = component else { return true };
        !multiline
            && matches!(self.components.get(index + 1),
            Some(Component::Actions{items}) if items.len() <= 2 && items.iter().any(|item|item.id == *id))
    }

    fn valid(&self) -> bool {
        let mut ids = BTreeSet::new();
        (1..=24).contains(&self.components.len())
            && valid_state(&self.state)
            && self.components.iter().filter(|c| matches!(c, Component::Board { .. })).count() <= 1
            && self.components.iter().enumerate().all(|(i, c)| c.valid() && self.valid_binding(i, c))
            && self.inputs().count() <= MAX_FIELDS
            && self.actions().count() <= 128
            && self.inputs().all(|(id, _)| id > 0 && ids.insert(id))
            && self.actions().all(|a| a.id > 0 && ids.insert(a.id) && label(&a.label))
    }
}

impl Component {
    fn valid(&self) -> bool {
        match self {
            Self::Section { label: s, items } => label(s) && (1..=2).contains(&items.len()),
            Self::Heading { label: s } | Self::Text { label: s } | Self::List { label: s, .. } => label(s),
            Self::Input { label: s, multiline, value, .. } => label(s) && valid_value(value, *multiline),
            Self::Actions { items } => (1..=4).contains(&items.len()),
            Self::Board { lists, selected } => valid_board(lists, *selected),
            Self::Columns { lists } => (1..=3).contains(&lists.len()) && lists.iter().all(|l| label(&l.label)),
        }
    }
}

pub fn valid_value(s: &str, multiline: bool) -> bool {
    s.len() <= if multiline { 8192 } else { 256 } && !s.chars().any(|c| c.is_control() && !(multiline && c == '\n'))
}
fn label(s: &str) -> bool {
    !s.trim().is_empty() && valid_value(s, false)
}
fn valid_state(s: &str) -> bool {
    s.len() <= 640 * 1024 && !s.chars().any(char::is_control)
}
fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid panel message")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn enter_requires_an_action_button_and_section_ids_are_unique() {
        let input = |id| Component::Input {
            id: 1,
            enter: Some(id),
            label: "Search".into(),
            multiline: false,
            value: String::new(),
        };
        let mut view = View {
            components: vec![
                Component::Section { label: "Group".into(), items: vec![Item { id: 2, label: "More".into() }] },
                input(2),
                Component::Actions { items: vec![Item { id: 3, label: "Go".into() }] },
            ],
            state: String::new(),
        };
        assert!(!view.valid());
        view.components[1] = input(3);
        assert!(view.valid() && view.accepts(2, &[Field { id: 1, value: String::new() }]));
        view.components.push(Component::Actions { items: vec![Item { id: 2, label: "Clash".into() }] });
        assert!(!view.valid());
    }

    #[test]
    fn read_only_and_arbitrary_layouts_need_no_implicit_controls() {
        let mut view = View { components: vec![Component::Text { label: "Ready".into() }], state: String::new() };
        assert!(view.valid());
        assert!(!view.accepts(1, &[]));
        for id in 1..=8 {
            view.components.push(Component::Input {
                id,
                enter: None,
                label: "Item".into(),
                multiline: false,
                value: String::new(),
            });
        }
        assert!(view.valid());
        view.components
            .push(Component::List { label: "Open".into(), items: vec![Item { id: 1, label: "Duplicate".into() }] });
        assert!(!view.valid());
    }

    #[test]
    fn only_the_current_actions_and_complete_ordered_inputs_are_accepted() {
        let input =
            |id| Component::Input { id, enter: None, label: "Item".into(), multiline: false, value: String::new() };
        let actions = || Component::Actions { items: vec![Item { id: 3, label: "Apply".into() }] };
        let mut view = View { components: vec![input(1), input(2), actions()], state: String::new() };
        let mut fields = [Field { id: 1, value: "a".into() }, Field { id: 2, value: "b".into() }];
        assert!(view.valid() && view.accepts(3, &fields));
        assert!(!view.accepts(4, &fields));
        assert!(!view.accepts(3, &fields[..1]));
        fields.reverse();
        assert!(!view.accepts(3, &fields));
        fields.reverse();
        fields[0].value.push('\n');
        assert!(!view.accepts(3, &fields));
        view.components.push(actions());
        assert!(!view.valid());
        view.components = (1..=9).map(input).collect();
        assert!(!view.valid());
    }
}
