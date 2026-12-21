//! The editor and board project a single sequence of stable record IDs.
mod view;
use serde::{Deserialize, Serialize};
use yori_panel_api::{Event, Field, View, object, valid_value};

const SAVE: u16 = 1;
const MOVE: u16 = 2;
const NEW: u16 = 3;
const SWITCH: u16 = 4;
const ADD: u16 = 5;
const TRASH: u16 = 6;
const UNDO: u16 = 7;
const RENAME: u16 = 8;
const SEARCH: u16 = 9;
const FIRST_CARD: u16 = 10;
const CAPTURE_FAILED: &str = "Capture failed · Notebook full";
const CAPACITY: usize = 32;
const TITLE: u16 = 100;
const BODY: u16 = 101;
const QUERY: u16 = 102;
const COLUMN: u16 = 103;
const COLUMNS: u16 = 104;
const BACK: u16 = 105;
const LANES: usize = 3;

#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Draft {
    title: String,
    text: String,
}
impl Draft {
    fn valid(&self) -> bool {
        valid_value(&self.title, false) && valid_value(&self.text, true)
    }
}

#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Note {
    #[serde(deserialize_with = "object::object")]
    draft: Draft,
    lane: usize,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Notebook {
    #[serde(deserialize_with = "object::objects")]
    notes: Vec<Note>,
    selected: usize,
    lanes: Vec<String>,
    trash: Vec<usize>,
    #[serde(default)]
    placeholder: bool,
    list: bool,
    #[serde(skip)]
    query: String,
    #[serde(default)]
    editing_columns: Option<bool>,
    #[serde(default)]
    column: String,
    #[serde(skip)]
    notice: Option<&'static str>,
}

impl Notebook {
    pub(crate) fn update(&mut self, event: Event) -> Option<View> {
        self.notice = None;
        match event {
            Event::Open { fields, state } => {
                *self = Self::restore(&state)?;
                // Earlier snapshots always included the column draft, even on the list.
                self.editing_columns.get_or_insert(fields.len() == 4);
                if !fields.is_empty() {
                    self.apply(fields)?;
                }
            }
            Event::Submit { action, fields } => {
                self.apply(fields)?;
                self.placeholder &= action == UNDO;
                self.submit(action)?;
            }
            Event::Move { item, column, fields } => {
                self.apply(fields)?;
                self.placeholder = false;
                let index = self.index(item)?;
                let lane = usize::from(column.checked_sub(1)?);
                self.lanes.get(lane)?;
                self.notes[index].lane = lane;
                self.selected = index;
            }
            Event::Selection { text, fields } => {
                self.apply(fields)?;
                self.create(Draft { title: "Selection".into(), text });
            }
            Event::Project { name, fields } => {
                self.apply(fields)?;
                self.create(Draft { title: name, text: String::new() });
            }
        }
        self.view()
    }
    fn restore(state: &str) -> Option<Self> {
        if state.is_empty() {
            return Some(Self {
                notes: vec![Note::default()],
                lanes: vec!["Ideas".into(), "Done".into()],
                ..Self::default()
            });
        }
        let book: Self = object::parse(state.as_bytes()).ok()?;
        let mut ids = std::collections::BTreeSet::new();
        if book.notes.len() > CAPACITY
            || book.selected >= book.notes.len()
            || !valid_value(&book.column, false)
            || !book.valid_placeholder()
            || !book.valid_lanes()
            || !book.notes.iter().all(|n| n.lane < book.lanes.len() && n.draft.valid())
            || !book.trash.iter().all(|&i| i < book.notes.len() && i != book.selected && ids.insert(i))
        {
            return None;
        }
        Some(book)
    }
    fn valid_placeholder(&self) -> bool {
        !self.placeholder
            || (self.selected + 1 == self.notes.len()
                && self.trash.len() == self.selected
                && self.selected != 0
                && self.notes[self.selected].draft.title.is_empty()
                && self.notes[self.selected].draft.text.is_empty())
    }
    fn valid_lanes(&self) -> bool {
        let mut names = std::collections::BTreeSet::new();
        (2..=LANES).contains(&self.lanes.len())
            && self.lanes.iter().all(|s| valid_name(s) && names.insert(s.to_lowercase()))
    }
    fn apply(&mut self, mut fields: Vec<Field>) -> Option<()> {
        if self.editing_columns? {
            let column = fields.pop()?;
            if column.id != COLUMN || !valid_value(&column.value, false) {
                return None;
            }
            self.column = column.value;
        }
        let [title, body, query]: [Field; 3] = fields.try_into().ok()?;
        if [title.id, body.id, query.id] != [TITLE, BODY, QUERY] || !valid_value(&query.value, false) {
            return None;
        }
        let draft = Draft { title: title.value, text: body.value };
        if !draft.valid() {
            return None;
        }
        self.placeholder &= draft.title.is_empty() && draft.text.is_empty();
        self.notes[self.selected].draft = draft;
        self.query = query.value;
        Some(())
    }
    fn submit(&mut self, id: u16) -> Option<()> {
        match id {
            SAVE => {}
            MOVE => {
                let lane = &mut self.notes[self.selected].lane;
                *lane = (*lane + 1) % self.lanes.len();
            }
            NEW => self.create(Draft::default()),
            SWITCH => self.list = !self.list,
            SEARCH => {
                self.editing_columns = Some(false);
                self.list = true;
            }
            COLUMNS | BACK => self.editing_columns = Some(id == COLUMNS),
            ADD | RENAME => self.name_column(id),
            TRASH => self.discard(),
            UNDO => {
                if std::mem::take(&mut self.placeholder) {
                    self.notes.pop()?;
                }
                self.selected = self.trash.pop()?;
                self.query.clear();
            }
            _ => self.selected = self.index(id)?,
        }
        Some(())
    }
    fn index(&self, id: u16) -> Option<usize> {
        let i = usize::from(id.checked_sub(FIRST_CARD)?);
        (i < self.notes.len() && !self.trash.contains(&i)).then_some(i)
    }
    fn create(&mut self, draft: Draft) {
        if self.notes.len() == CAPACITY {
            self.notice = Some(CAPTURE_FAILED);
            return;
        }
        self.placeholder = false;
        self.selected = self.notes.len();
        self.notes.push(Note { draft, lane: 0 });
        self.query.clear();
    }
    fn discard(&mut self) {
        let i = self.selected;
        if let Some(next) = (0..self.notes.len()).find(|j| *j != i && !self.trash.contains(j)) {
            self.selected = next;
        } else if self.notes.len() < CAPACITY {
            self.create(Draft::default());
            self.placeholder = true;
        } else {
            self.notice = Some("Keep one editable note · undo trash to switch");
            return;
        }
        self.trash.push(i);
    }
    fn name_column(&mut self, action: u16) {
        let name = self.column.trim();
        if !valid_name(name) || self.lanes.iter().any(|s| s.to_lowercase() == name.to_lowercase()) {
            self.notice = Some("Use a unique name · 1–32 bytes");
            return;
        }
        if action == RENAME {
            self.lanes[self.notes[self.selected].lane] = name.into();
        } else if self.lanes.len() < LANES {
            self.lanes.push(name.into());
        } else {
            self.notice = Some("Three columns maximum");
            return;
        }
        self.column.clear();
        self.editing_columns = Some(false);
        self.list = false;
    }
}
fn valid_name(s: &str) -> bool {
    !s.trim().is_empty() && s.len() <= 32 && valid_value(s, false)
}
