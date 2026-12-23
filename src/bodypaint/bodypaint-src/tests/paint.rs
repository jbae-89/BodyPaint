//! Randomize and Remove against a stand-in SolidCraft. tools/hosttest.py covers the real engine.
use std::collections::BTreeSet;

use bodypaint::paint::{randomize, remove, Host};
use serde_json::{json, Map, Value};

#[derive(Default)]
struct Fake {
    selection: Value,
    /// Each body's own look, as `appearance.list` gives it.
    looks: Map<String, Value>,
    kept: Map<String, Value>,
    /// (original, copy): the copy follows while it looks the same, as pattern and mirror copies do.
    copies: Vec<(String, String)>,
    edits: u32,
}

impl Host for Fake {
    type Error = String;
    fn run(&mut self, command: &str, args: Value) -> Result<Value, String> {
        match command {
            "selection.get" => Ok(self.selection.clone()),
            "appearance.list" => Ok(json!({"bodies": self.looks})),
            "storage.get" => Ok(json!({"document": {"looks": self.kept}})),
            "storage.patch" => {
                self.kept.extend(args["patch"]["looks"].as_object().unwrap().clone());
                Ok(json!({}))
            }
            "appearance.assign" => {
                self.edits += 1;
                let look = args.get("color").map(|color| {
                    let mut look = json!({"name": args.get("name").unwrap_or(&json!("Custom")), "color": color, "opacity": args.get("opacity").unwrap_or(&json!(1.0))});
                    if let Some(pbr) = args.get("pbr") {
                        look["pbr"] = pbr.clone();
                    }
                    look
                });
                for body in args["bodies"].as_array().unwrap() {
                    let body = body.as_str().unwrap();
                    let old = self.looks.get(body).cloned();
                    let followers = self.copies.iter().filter(|(from, copy)| from == body && self.looks.get(copy) == old.as_ref());
                    let names: Vec<String> = followers.map(|(_, copy)| copy.clone()).chain([body.to_string()]).collect();
                    for name in names {
                        match &look {
                            Some(look) => self.looks.insert(name, look.clone()),
                            None => self.looks.remove(&name),
                        };
                    }
                }
                Ok(json!({}))
            }
            _ => Err(format!("unexpected command {command}")),
        }
    }
    fn seed(&mut self) -> Result<String, String> {
        Ok(format!("revision {}", self.edits))
    }
    fn refuse(&self, why: &str) -> String {
        why.into()
    }
}

impl Fake {
    fn select(&mut self, names: &[&str]) {
        let items: Vec<Value> = names.iter().map(|n| json!({"type": "body", "name": n})).collect();
        self.selection = json!({"count": items.len(), "items": items});
    }
    fn color(&self, body: &str) -> &str {
        self.looks[body]["color"].as_str().unwrap()
    }
}

#[test]
fn each_selected_body_gets_its_own_color_and_the_rest_keep_theirs() {
    let mut f = Fake::default();
    f.looks.insert("D".into(), json!({"name": "Custom", "color": "#00ff00", "opacity": 0.4}));
    f.select(&["A", "B", "C"]);
    assert_eq!(randomize(&mut f).unwrap(), json!({"painted": 3}));
    assert_eq!(["A", "B", "C"].map(|b| f.color(b)).into_iter().collect::<BTreeSet<_>>().len(), 3);
    assert_eq!(f.looks["D"], json!({"name": "Custom", "color": "#00ff00", "opacity": 0.4}));
}

#[test]
fn remove_restores_the_first_look_after_several_randomizes() {
    let mut f = Fake::default();
    f.looks.insert("B".into(), json!({"name": "Copper", "color": "#b87333", "opacity": 1.0, "pbr": {"metallic": 1.0, "roughness": 0.3, "dielectric_ior": 1.5}}));
    f.looks.insert("C".into(), json!({"name": "Custom", "color": "#123456", "opacity": 0.5}));
    let before = f.looks.clone();
    f.select(&["A", "B", "C"]);
    let mut seen = BTreeSet::new();
    for _ in 0..4 {
        randomize(&mut f).unwrap();
        seen.insert(f.color("A").to_string());
    }
    assert!(seen.len() > 1, "Randomize again gives new colours");
    f.select(&["B"]);
    assert_eq!(remove(&mut f).unwrap(), json!({"removed": 1}));
    assert_eq!(f.looks["B"], before["B"]);
    assert_ne!(f.looks["C"], before["C"], "only the selected body");
    f.select(&["A", "B", "C"]);
    assert_eq!(remove(&mut f).unwrap(), json!({"removed": 2}));
    assert_eq!(f.looks, before);
}

#[test]
fn a_color_set_by_hand_afterwards_is_kept() {
    let mut f = Fake::default();
    f.select(&["A"]);
    randomize(&mut f).unwrap();
    f.looks.insert("A".into(), json!({"name": "Custom", "color": "#ff0000", "opacity": 1.0}));
    assert!(remove(&mut f).unwrap_err().contains("none of the selected bodies"));
    assert_eq!(f.color("A"), "#ff0000");
}

#[test]
fn only_bodies_count_as_selected() {
    let mut f = Fake::default();
    for selection in [json!({"items": []}), json!({"items": [{"type": "face", "body": "A", "index": 0}, {"type": "occurrence", "path": [1]}]})] {
        f.selection = selection;
        assert!(randomize(&mut f).unwrap_err().contains("select one or more bodies"));
        assert!(remove(&mut f).unwrap_err().contains("select one or more bodies"));
    }
    assert_eq!(f.edits, 0);
}

#[test]
fn placed_copies_of_a_part_are_one_body() {
    let mut f = Fake::default();
    f.selection = json!({"items": [
        {"type": "body", "name": "KB", "component": {"id": 1}},
        {"type": "body", "name": "KB (K:2)", "source_body": "KB", "component": {"id": 1}},
    ]});
    assert_eq!(randomize(&mut f).unwrap(), json!({"painted": 1}));
    assert_eq!(f.looks.keys().collect::<Vec<_>>(), ["KB"]);
}

#[test]
fn an_unselected_mirror_copy_stays_as_it_was() {
    let mut f = Fake { copies: vec![("A".into(), "A mirrored".into())], ..Fake::default() };
    f.select(&["A"]);
    randomize(&mut f).unwrap();
    assert_eq!(f.looks.keys().collect::<Vec<_>>(), ["A"]);
}

#[test]
fn many_bodies_stay_within_the_runs_command_calls() {
    let mut f = Fake::default();
    let names: Vec<String> = (0..1000).map(|i| format!("N{i}")).collect();
    f.looks.insert("N7".into(), json!({"name": "Custom", "color": "#abcdef", "opacity": 1.0}));
    let before = f.looks.clone();
    f.select(&names.iter().map(String::as_str).collect::<Vec<_>>());
    assert_eq!(randomize(&mut f).unwrap(), json!({"painted": 1000}));
    assert!(f.edits <= 200, "{} calls", f.edits);
    assert_eq!(f.looks.len(), 1000);
    remove(&mut f).unwrap();
    assert_eq!(f.looks, before);
}
