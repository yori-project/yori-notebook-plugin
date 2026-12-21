use serde_json::{Value, json};
use std::io::Write;
use std::process::{Command, Output, Stdio};

fn run(bytes: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_yori-notebook-plugin"))
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    std::thread::scope(|scope| {
        let writer = scope.spawn(move || stdin.write_all(bytes));
        let result = child.wait_with_output().unwrap();
        if let Err(e) = writer.join().unwrap() {
            assert_eq!(e.kind(), std::io::ErrorKind::BrokenPipe);
            assert!(!result.status.success());
        }
        result
    })
}

fn event(turn: u64, action: u16, title: &str, text: &str, state: &str) -> String {
    let action = if action == 0 { json!({"kind":"open"}) } else { json!({"kind":"submit","id":action}) };
    format!(
        "{}\n",
        json!({"api":4,"turn":turn,"action":action,"fields":[{"id":100,"value":title},{"id":101,"value":text},{"id":102,"value":""}],"state":state})
    )
}

fn open() -> String {
    format!("{}\n", json!({"api":4,"turn":0,"action":{"kind":"open"},"fields":[],"state":""}))
}

fn views(input: String) -> Vec<Value> {
    let out = run(input.as_bytes());
    assert!(out.status.success(), "{:?}", out.status);
    serde_json::Deserializer::from_slice(&out.stdout).into_iter().map(Result::unwrap).collect()
}

#[test]
fn same_record_survives_edit_move_reselection_and_restart() {
    let input = open()
        + &event(1, 1, "First", "draft", "")
        + &event(2, 2, "Revised", "note\n文", "")
        + &event(3, 3, "Revised", "note\n文", "")
        + &event(4, 10, "Second", "second", "");
    let v = views(input);
    assert_eq!(v.len(), 5);
    assert_eq!(component(&v[1], "board")["lists"][0]["items"][0]["id"], 10);
    assert_eq!(component(&v[4], "board")["lists"][1]["items"][0], json!({"id":10,"label":"Revised"}));
    assert_eq!(component(&v[4], "board")["lists"][0]["items"][0]["label"], "Second");
    assert_eq!(v[4]["components"][2]["value"], "note\n文");
    let snapshot = v[4]["state"].as_str().unwrap();
    let restored = views(event(0, 0, "", "", snapshot) + &event(1, 2, "Restored", "two\nlines", ""));
    assert_eq!(restored[0]["components"][1]["value"], "");
    assert_eq!(restored[0]["components"][2]["value"], "");
    assert_eq!(component(&restored[1], "board")["lists"][0]["items"][0], json!({"id":10,"label":"Restored"}));
    assert_eq!(component(&restored[1], "board")["lists"][1]["items"], json!([]));
}

#[test]
fn refuses_invalid_requests_without_an_extra_reply() {
    let valid = event(1, 1, "", "", "");
    for bad in [
        event(1, 0, "", "", ""),
        event(0, 1, "", "", ""),
        event(1, 11, "", "", ""),
        event(1, 1, "line\nbreak", "", ""),
        event(1, 1, "", "bad\r", ""),
        event(1, 1, "", "", &"x".repeat(100)),
        event(1, 1, &"é".repeat(129), "", ""),
        event(1, 1, "", &"x".repeat(8193), ""),
        valid.replace("\"api\":4", "\"api\":2"),
        valid.replacen('{', "{\"api\":4,", 1),
        valid.replacen('{', "{\"exec\":true,", 1),
        valid.trim_end().to_string(),
        "x".repeat(2 * 1024 * 1024 + 1),
    ] {
        let out = run((open() + &bad).as_bytes());
        assert!(!out.status.success());
        assert_eq!(out.stdout.iter().filter(|&&b| b == b'\n').count(), 1);
    }
    assert!(!run(open().replace(r#""kind":"open""#, r#""kind":"open","id":1"#).as_bytes()).status.success());
    assert!(!run(b"[4,0,{\"kind\":\"open\"},[],\"\"]\n").status.success());
    let notes = vec![json!({"draft":{"title":"","text":""},"lane":0}); 33];
    let full = json!({"selected":0,"notes":notes,"trash":[],"lanes":["A","B"],"list":false}).to_string();
    for state in [
        &full,
        r#"{"selected":0,"notes":[[{"title":"","text":""},true]]}"#,
        r#"{"selected":0,"notes":[{"draft":["",""],"done":true}]}"#,
        "{",
        "{}",
        r#"{"selected":1,"notes":[]}"#,
        r#"{"selected":0,"notes":[{"draft":{"title":"bad\n","text":""},"done":true}]}"#,
    ] {
        assert!(!run(event(0, 0, "", "", state).as_bytes()).status.success());
    }
}

#[test]
fn every_full_card_can_be_saved_and_restored() {
    let mut input = open();
    let title = "\"".repeat(256);
    let text = "\n\\".repeat(4096);
    for turn in 1..=32 {
        input += &event(turn, if turn == 32 { 1 } else { 3 }, &title, &text, "");
    }
    let v = views(input);
    let last = v.last().unwrap();
    assert_eq!(component(last, "board")["lists"][0]["items"].as_array().unwrap().len(), 32);
    assert_eq!(last["components"][3]["items"].as_array().unwrap().len(), 2);
    let restored = views(event(0, 0, &title, &text, last["state"].as_str().unwrap()));
    assert_eq!(restored[0]["components"][2]["value"], text);
}

#[test]
fn opens_existing_records_without_erasing_unsupplied_fields() {
    let records = r#"{"notes":[{"draft":{"title":"Saved","text":"Line one\nLine two"},"lane":1}],"selected":0,"lanes":["Ideas","Done"],"trash":[],"list":false}"#;
    let mut request = json!({"api":4,"turn":0,"action":{"kind":"open"},"fields":[],"state":records});
    let restored = views(format!("{request}\n"));
    assert_eq!(restored[0]["components"][1]["value"], "Saved");
    assert_eq!(restored[0]["components"][2]["value"], "Line one\nLine two");
    for fields in [
        json!([{"id":100,"value":"lost"}]),
        json!([{"id":100,"value":""},{"id":100,"value":""}]),
        json!([{"id":100,"value":""},{"id":9,"value":""}]),
        json!([{"id":101,"value":""},{"id":100,"value":""}]),
        json!([[100, ""], [101, ""]]),
    ] {
        request["fields"] = fields;
        assert!(!run(format!("{request}\n").as_bytes()).status.success());
    }
}

#[test]
fn searchable_board_custom_column_and_undo_keep_the_same_record() {
    let input = open()
        + &event(1, 104, "Rose", "petals", "")
        + &columns(&event(2, 5, "Rose", "petals", ""), "Later")
        + &event(3, 6, "Rose", "petals", "")
        + &event(4, 7, "", "", "");
    let replies = views(input);
    let board = component(&replies[2], "board");
    assert_eq!(board["lists"][2], json!({"id":3,"label":"Later","items":[]}));
    let moved = views(
        event(0, 0, "Rose", "petals", replies[2]["state"].as_str().unwrap())
            + &event(1, 2, "Rose", "petals", "")
            + &event(2, 2, "Rose", "petals", ""),
    );
    let again = views(event(0, 0, "Rose", "petals", moved[2]["state"].as_str().unwrap()));
    let lanes = &component(&again[0], "board")["lists"];
    assert_eq!(lanes[2], json!({"id":3,"label":"Later","items":[{"id":10,"label":"Rose"}]}));
    assert_eq!(lanes[0]["items"], json!([]));
    assert_eq!(lanes[1]["items"], json!([]));
    assert_eq!(replies[4]["components"][1]["value"], "Rose");
}

#[test]
fn drag_a_different_record_then_find_it_by_body_and_restore_trash() {
    let mut input = open() + &event(1, 3, "Rose", "petals", "");
    let mut drag: Value = serde_json::from_str(&event(2, 1, "Sky", "blue", "")).unwrap();
    drag["action"] = json!({"kind":"move","item":10,"column":2});
    input += &format!("{drag}\n");
    let mut search: Value = serde_json::from_str(&event(3, 9, "Rose", "petals", "")).unwrap();
    search["fields"][2]["value"] = "pet".into();
    input += &format!("{search}\n");
    input += &event(4, 6, "Rose", "petals", "");
    let v = views(input);
    assert_eq!(component(&v[2], "board")["lists"][1]["items"][0]["id"], 10);
    assert_eq!(component(&v[3], "list")["items"].as_array().unwrap().len(), 1);
    assert_eq!(v[4]["components"][1]["value"], "Sky");
    let again = views(event(0, 0, "Sky", "blue", v[4]["state"].as_str().unwrap()) + &event(1, 7, "Sky", "blue", ""));
    assert_eq!(again[1]["components"][0]["label"], "Note · Done");
    assert_eq!(again[1]["components"][1]["value"], "Rose");
}

#[test]
fn receiving_a_selection_preserves_a_cleared_card() {
    let mut share: Value = serde_json::from_str(&event(2, 1, "", "", "")).unwrap();
    share["action"] = json!({"kind":"selection","text":"morning"});
    let v = views(open() + &event(1, 2, "Saved", "", "") + &format!("{share}\n"));
    assert_eq!(component(&v[2], "board")["lists"][1]["items"][0]["label"], "Untitled 1");
    assert_eq!(v[2]["components"][2]["value"], "morning");
}

#[test]
fn rejects_invalid_restores_one_invariant_at_a_time() {
    let snapshot = views(open());
    let state: Value = serde_json::from_str(snapshot[0]["state"].as_str().unwrap()).unwrap();
    for (path, bad) in [
        ("/notes/0/draft/title", json!("line\nbreak")),
        ("/notes/0/draft", json!(["", ""])),
        ("/notes/0/lane", json!(2)),
        ("/selected", json!(1)),
        ("/trash", json!([0])),
        ("/lanes", json!(["Work", "work"])),
        ("/lanes", json!(["A", " "])),
        ("/lanes", json!(["A", "B", "C", "D"])),
    ] {
        let mut copy = state.clone();
        *copy.pointer_mut(path).unwrap() = bad;
        assert!(!run(event(0, 0, "", "", &copy.to_string()).as_bytes()).status.success());
    }
    for index in 0..3 {
        let mut request: Value = serde_json::from_str(&event(0, 0, "", "", &state.to_string())).unwrap();
        request["fields"][index]["id"] = json!(106);
        assert!(!run(format!("{request}\n").as_bytes()).status.success());
    }
}

fn component(view: &Value, kind: &str) -> Value {
    view["components"].as_array().unwrap().iter().find(|c| c["kind"] == kind).unwrap().clone()
}

#[test]
fn search_has_its_own_enter_and_column_controls_are_contextual() {
    let v = views(open());
    let components = v[0]["components"].as_array().unwrap();
    assert_eq!(components.iter().find(|c| c["id"] == 102).unwrap()["enter"], 9);
    assert!(!components.iter().any(|c| c["id"] == 103));
    assert_eq!(components[0]["items"][0]["id"], 6);
    assert!(
        components
            .iter()
            .any(|c| c["items"].as_array().is_some_and(|items| items.iter().any(|item| item["id"] == 104)))
    );
    let list = views(open() + &event(1, 4, "", "", ""));
    assert!(!list[1]["components"].to_string().contains("Column"));
}

fn columns(request: &str, draft: &str) -> String {
    let mut value: Value = serde_json::from_str(request).unwrap();
    value["fields"].as_array_mut().unwrap().push(json!({"id":103,"value":draft}));
    format!("{value}\n")
}

#[test]
fn old_four_field_snapshots_preserve_blanks_trash_and_pending_column_after_back() {
    for list in [true, false] {
        let state = json!({"selected":0,"notes":[{"draft":{"title":"Saved","text":"before"},"lane":0},
            {"draft":{"title":"Gone","text":""},"lane":1}],"trash":[1],"lanes":["Ideas","Done"],"list":list})
        .to_string();
        let opened = columns(&event(0, 0, "", "", &state), "Later");
        let replies = views(opened + &columns(&event(1, 105, "", "", ""), "Later"));
        let ids = |r: &Value| {
            r["components"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|c| c["kind"] == "input")
                .map(|c| (c["id"].as_u64().unwrap(), c["value"].as_str().unwrap().to_string()))
                .collect::<Vec<_>>()
        };
        assert_eq!(ids(&replies[0]), [(100, "".into()), (101, "".into()), (102, "".into()), (103, "Later".into())]);
        assert_eq!(ids(&replies[1]).len(), 3);
        let kind = if list { "list" } else { "board" };
        assert_eq!(component(&replies[1], kind)["kind"], kind);
        assert!(replies[1]["components"].to_string().contains("Undo"));
        let mut input = event(0, 0, "", "", replies[1]["state"].as_str().unwrap());
        if list {
            input += &event(1, 4, "", "", "");
        }
        input += &event(if list { 2 } else { 1 }, 104, "", "", "");
        assert_eq!(ids(views(input).last().unwrap())[3].1, "Later");
    }
}

#[test]
fn undo_only_reclaims_the_untouched_placeholder() {
    for (title, expected) in [("", 1), ("Replacement", 2)] {
        let input = open() + &event(1, 6, "Original", "draft", "") + &event(2, 7, title, "", "");
        let v = views(input);
        let state: Value = serde_json::from_str(v[2]["state"].as_str().unwrap()).unwrap();
        assert_eq!(state["notes"].as_array().unwrap().len(), expected);
        assert_eq!(state["notes"][0]["draft"]["title"], "Original");
        if expected == 2 {
            assert_eq!(state["notes"][1]["draft"]["title"], title);
        }
    }
}

#[test]
fn board_controls_are_separate_from_the_search_action() {
    let v = views(open());
    let components = v[0]["components"].as_array().unwrap();
    let board = components.iter().find(|c| c["label"] == "Board").unwrap();
    assert_eq!(board["items"].as_array().unwrap().len(), 2);
    let search = components.iter().position(|c| c["id"] == 102).unwrap();
    assert_eq!(components[search + 1]["items"], json!([{"id":9,"label":"Find"}]));
}

#[test]
fn column_editor_restores_rename_and_rejects_an_invalid_fourth_field() {
    let edited = views(open() + &event(1, 104, "Birds", "water", ""));
    let state = edited.last().unwrap()["state"].as_str().unwrap();
    let restored = columns(&event(0, 0, "Birds", "water", state), "Lake");
    let replies = views(restored.clone() + &columns(&event(1, 8, "Birds", "water", ""), "Lake"));
    let lanes = component(&replies[1], "board");
    assert_eq!(lanes["lists"][0]["label"], "Lake");
    assert_eq!(lanes["lists"][0]["items"][0]["label"], "Birds");
    for bad in [
        event(0, 0, "Birds", "water", state),
        restored.replace("\"id\":103", "\"id\":104"),
        columns(&event(0, 0, "Birds", "water", state), "bad\nname"),
    ] {
        assert!(!run(bad.as_bytes()).status.success());
    }
}

#[test]
fn undo_after_restart_preserves_a_new_body_or_an_explicitly_saved_blank() {
    let v = views(open() + &event(1, 6, "Original", "body", ""));
    let state = v[1]["state"].as_str().unwrap();
    for (text, save, count) in [("", false, 1), ("draft", false, 2), ("", true, 2)] {
        let mut input = event(0, 0, "", text, state);
        if save {
            input += &event(1, 1, "", text, "");
        }
        input += &event(if save { 2 } else { 1 }, 7, "", text, "");
        let replies = views(input);
        let book: Value = serde_json::from_str(replies.last().unwrap()["state"].as_str().unwrap()).unwrap();
        assert_eq!(book["notes"].as_array().unwrap().len(), count);
        assert_eq!(book["notes"][0]["draft"]["title"], "Original");
        if count == 2 {
            assert_eq!(book["notes"][1]["draft"]["text"], text);
        }
    }
}

#[test]
fn full_capture_is_explicit_preserves_drafts_and_never_replays() {
    let mut input = open();
    for i in 1..=31 {
        input += &event(i, 3, "Saved", "body", "");
    }
    input += &event(32, 6, "Trashed", "keep", "");
    let state = views(input).pop().unwrap()["state"].as_str().unwrap().to_owned();
    for action in [json!({"kind":"selection","text":"private"}), json!({"kind":"project","name":"private"})] {
        for editing in [false, true] {
            let mut input = event(0, 0, "Draft", "new body", &state);
            let mut request: Value = serde_json::from_str(&event(1, 1, "Draft", "new body", "")).unwrap();
            request["action"] = action.clone();
            if editing {
                input += &event(1, 104, "Draft", "new body", "");
                request["turn"] = 2.into();
                request["fields"].as_array_mut().unwrap().push(json!({"id":103,"value":""}));
            }
            let replies = views(input + &format!("{request}\n"));
            let failed = replies.last().unwrap();
            assert_eq!(failed["state"], replies[replies.len() - 2]["state"]);
            assert!(failed["components"][0]["label"].as_str().unwrap().contains("Capture failed"));
            assert!(!failed.to_string().contains("private"));
            if !editing {
                let undo = views(
                    event(0, 0, "Draft", "new body", failed["state"].as_str().unwrap())
                        + &event(1, 7, "Draft", "new body", ""),
                );
                assert_eq!(undo[1]["components"][1]["value"], "Trashed");
                let records: Value = serde_json::from_str(undo[1]["state"].as_str().unwrap()).unwrap();
                assert_eq!(records["notes"][0]["draft"]["text"], "new body");
                assert_eq!(records["notes"].as_array().unwrap().len(), 32);
            }
        }
    }
}

#[test]
fn undo_can_free_only_the_generated_blank_then_retry_needs_fresh_capture() {
    let mut input = open();
    for i in 1..=31 {
        input += &event(i, 6, "Original", "kept", "");
    }
    let capture = |turn, text: &str, title: &str, body: &str| {
        let mut request: Value = serde_json::from_str(&event(turn, 1, title, body, "")).unwrap();
        request["action"] = json!({"kind":"selection","text":text});
        format!("{request}\n")
    };
    let failed = views(input + &capture(32, "rejected", "", "")).pop().unwrap();
    assert!(failed["components"][0]["label"].as_str().unwrap().contains("Capture failed"));
    let restart = event(0, 0, "", "", failed["state"].as_str().unwrap());
    let replies = views(restart + &event(1, 7, "", "", "") + &capture(2, "fresh", "Original", "kept"));
    assert!(!format!("{replies:?}").contains("rejected"));
    let book = |index: usize| serde_json::from_str::<Value>(replies[index]["state"].as_str().unwrap()).unwrap();
    assert_eq!(book(1)["notes"].as_array().unwrap().len(), 31);
    assert_eq!(book(2)["notes"][31]["draft"]["text"], "fresh");
}
