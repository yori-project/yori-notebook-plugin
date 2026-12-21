use super::*;
use yori_panel_api::{Component, Item, List};

impl Notebook {
    pub(super) fn view(&self) -> Option<View> {
        let note = &self.notes[self.selected];
        let mut controls = vec![
            item(SAVE, "Save note"),
            item(MOVE, &format!("Move to {}", self.lanes[(note.lane + 1) % self.lanes.len()])),
        ];
        if self.notes.len() < CAPACITY {
            controls.push(item(NEW, "New note"));
        }
        let full = self.notice == Some(CAPTURE_FAILED);
        let mut components = vec![
            if full {
                Component::Heading { label: CAPTURE_FAILED.into() }
            } else {
                section(&format!("Note · {}", self.lanes[note.lane]), item(TRASH, "Trash"))
            },
            input(TITLE, if full { "Title · edit this note manually" } else { "Title" }, &note.draft.title),
            input(BODY, "Body", &note.draft.text),
            Component::Actions { items: controls },
        ];
        if let Some(&last) = self.trash.last() {
            let title = self.notes[last].card(last).label;
            let preview: String = title.chars().take(24).collect();
            components.push(section(&format!("Trashed · {preview}"), item(UNDO, "Undo trash")));
        }
        if full {
            components.push(Component::Text { label: "32 notes including trash · nothing imported".into() });
        } else if let Some(label) = self.notice
            && self.editing_columns != Some(true)
        {
            components.push(Component::Text { label: label.into() });
        }
        self.navigation(&mut components);
        Some(View { components, state: serde_json::to_string(self).ok()? })
    }
    fn navigation(&self, components: &mut Vec<Component>) {
        let editing = self.editing_columns == Some(true);
        if !editing {
            let heading = if self.list {
                section("Note list", item(SWITCH, "Board"))
            } else {
                Component::Section {
                    label: "Board".into(),
                    items: vec![item(COLUMNS, "Columns"), item(SWITCH, "List")],
                }
            };
            components.push(heading);
        }
        components.push(input(QUERY, "Search notes", &self.query));
        components.push(Component::Actions { items: vec![item(SEARCH, "Find")] });
        if editing {
            self.column_editor(components);
        } else {
            components.push(self.collection());
            if !self.list {
                components.push(Component::Text { label: "Drag cards or use Ctrl + ← / →".into() });
            }
        }
    }
    fn column_editor(&self, components: &mut Vec<Component>) {
        let lane = &self.lanes[self.notes[self.selected].lane];
        components.push(section("Edit columns", item(BACK, "Back")));
        components.push(input(
            COLUMN,
            self.notice.filter(|s| *s != CAPTURE_FAILED).unwrap_or("Column name"),
            &self.column,
        ));
        let mut items = Vec::new();
        if self.lanes.len() < LANES {
            items.push(item(ADD, "Add column"));
        }
        items.push(item(RENAME, &format!("Rename {lane}")));
        components.push(Component::Actions { items });
    }
    fn collection(&self) -> Component {
        let query = self.query.trim().to_lowercase();
        let mut lists: Vec<_> = self
            .lanes
            .iter()
            .enumerate()
            .map(|(i, label)| List { id: i as u16 + 1, label: label.clone(), items: vec![] })
            .collect();
        let mut rows = vec![];
        let mut selected = 0;
        for (i, note) in self.notes.iter().enumerate() {
            if self.trash.contains(&i) || !note.matches(&query) {
                continue;
            }
            let card = note.card(i);
            if i == self.selected {
                selected = card.id;
            }
            if self.list {
                rows.push(card);
            } else {
                lists[note.lane].items.push(card);
            }
        }
        if self.list {
            let label = if rows.is_empty() { "No matches" } else { "Notes" };
            Component::List { label: label.into(), items: rows }
        } else {
            Component::Board { selected, lists }
        }
    }
}
impl Note {
    fn matches(&self, query: &str) -> bool {
        self.draft.title.to_lowercase().contains(query) || self.draft.text.to_lowercase().contains(query)
    }
    fn card(&self, index: usize) -> Item {
        let label = if self.draft.title.trim().is_empty() {
            format!("Untitled {}", index + 1)
        } else {
            self.draft.title.clone()
        };
        Item { id: FIRST_CARD + index as u16, label }
    }
}
fn item(id: u16, label: &str) -> Item {
    Item { id, label: label.into() }
}
fn section(label: &str, action: Item) -> Component {
    Component::Section { label: label.into(), items: vec![action] }
}
fn input(id: u16, label: &str, value: &str) -> Component {
    Component::Input {
        id,
        enter: (id == QUERY).then_some(SEARCH),
        label: label.into(),
        multiline: id == BODY,
        value: value.into(),
    }
}
