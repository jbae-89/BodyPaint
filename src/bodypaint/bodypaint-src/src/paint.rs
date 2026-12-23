//! Randomize and Remove, over whatever runs the commands (SolidCraft, or a test).
//!
//! A painted body's look is labelled `BodyPaint` when the body had no look of its own before, or
//! `BodyPaint <key>` when it had one, kept under that key in the plugin's data in the design. The
//! label stays with the body through renames, and a look the user sets later drops it, so Remove
//! touches only what BodyPaint painted.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Map, Value, json};

use crate::color::{self, Rng};

const LABEL: &str = "BodyPaint";
/// Colours used at once. Each takes one command call, and a run has 256; more bodies share them.
const MAX_COLORS: usize = 200;

pub trait Host {
    type Error;
    fn run(&mut self, command: &str, args: Value) -> Result<Value, Self::Error>;
    /// Different after every edit.
    fn seed(&mut self) -> Result<String, Self::Error>;
    /// A refusal, in the user's words.
    fn refuse(&self, why: &str) -> Self::Error;
}

/// A body's own look as `appearance.list` gives it; `None` when it has none.
type Look = Option<Value>;

pub fn randomize<H: Host>(h: &mut H) -> Result<Value, H::Error> {
    let bodies = selected(h)?;
    let before = looks(h)?;

    // Bodies by label, keeping each look that isn't ours.
    let mut kept = Map::new();
    let mut by_label: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for body in &bodies {
        let label = match before.get(body) {
            None => LABEL.to_string(),
            Some(look) => match our_label(look) {
                Some(label) => label.to_string(),
                None => {
                    let key = format!("{:016x}", color::fnv(&look.to_string()));
                    kept.insert(key.clone(), look.clone());
                    format!("{LABEL} {key}")
                }
            },
        };
        by_label.entry(label).or_default().push(body.clone());
    }
    if by_label.len() > MAX_COLORS {
        return Err(h.refuse("these bodies have too many different looks to keep at once; select fewer"));
    }

    // One colour per body, until there are more bodies than colours.
    let spare = MAX_COLORS - by_label.len();
    let mut groups: Vec<(&String, Vec<&String>)> = Vec::new();
    for (label, members) in &by_label {
        let n = if bodies.len() <= MAX_COLORS { members.len() } else { (1 + members.len() * spare / bodies.len()).min(members.len()) };
        let start = groups.len();
        groups.extend((0..n).map(|_| (label, Vec::new())));
        for (i, body) in members.iter().enumerate() {
            groups[start + i % n].1.push(body);
        }
    }

    // Keep clear of the colours BodyPaint gave to bodies that aren't selected.
    let chosen: BTreeSet<&String> = bodies.iter().collect();
    let mut taken: Vec<[u8; 3]> = before
        .iter()
        .filter(|(body, look)| !chosen.contains(body) && our_label(look).is_some())
        .filter_map(|(_, look)| color::parse(look["color"].as_str()?))
        .collect();
    taken.sort_unstable();
    taken.dedup();
    let mut rng = Rng::from_text(&h.seed()?);
    let palette = color::palette(groups.len(), &taken, &mut rng);

    if !kept.is_empty() {
        h.run("storage.patch", json!({"patch": {"looks": kept}}))?;
    }
    for ((label, members), rgb) in groups.iter().zip(&palette) {
        h.run("appearance.assign", json!({"bodies": members, "color": color::hex(*rgb), "name": label}))?;
    }
    keep_others(h, &bodies, &before)?;
    Ok(json!({"painted": bodies.len()}))
}

pub fn remove<H: Host>(h: &mut H) -> Result<Value, H::Error> {
    let bodies = selected(h)?;
    let before = looks(h)?;
    let painted: Vec<(&String, &str)> = bodies.iter().filter_map(|b| Some((b, our_label(before.get(b)?)?))).collect();
    if painted.is_empty() {
        return Err(h.refuse("none of the selected bodies has a BodyPaint colour"));
    }
    let data = if painted.iter().any(|(_, label)| *label != LABEL) { h.run("storage.get", json!({}))? } else { Value::Null };
    let restore = painted.iter().map(|(body, label)| {
        let key = label[LABEL.len()..].trim_start();
        ((*body).clone(), data["document"]["looks"].get(key).cloned())
    });
    assign(h, restore.collect())?;
    keep_others(h, &bodies, &before)?;
    Ok(json!({"removed": painted.len()}))
}

/// The selected bodies, each once. Two placed copies of a part are one body.
fn selected<H: Host>(h: &mut H) -> Result<Vec<String>, H::Error> {
    let got = h.run("selection.get", json!({}))?;
    if got["all_bodies"] == true {
        return Err(h.refuse("too many bodies are selected; select at most 10,000"));
    }
    let items = got["items"].as_array().map(Vec::as_slice).unwrap_or_default();
    // SolidCraft says which part a placed copy shows for only the first items of a long selection.
    let resolved = got["detail_limit"].as_u64().map_or(items.len(), |n| n as usize);
    let assembly = items.iter().any(|i| i.get("component").is_some());
    let mut bodies = BTreeSet::new();
    for (i, item) in items.iter().enumerate() {
        if item["type"] != "body" {
            continue;
        }
        if assembly && i >= resolved {
            return Err(h.refuse(&format!("select at most {resolved} items at a time in an assembly")));
        }
        if let Some(name) = item["source_body"].as_str().or(item["name"].as_str()) {
            bodies.insert(name.to_string());
        }
    }
    if bodies.is_empty() {
        return Err(h.refuse("select one or more bodies first"));
    }
    Ok(bodies.into_iter().collect())
}

/// Every body that has a look of its own.
fn looks<H: Host>(h: &mut H) -> Result<Map<String, Value>, H::Error> {
    Ok(match h.run("appearance.list", json!({}))?["bodies"].take() {
        Value::Object(m) => m,
        _ => Map::new(),
    })
}

fn our_label(look: &Value) -> Option<&str> {
    let name = look["name"].as_str()?;
    let rest = name.strip_prefix(LABEL)?;
    let key = rest.strip_prefix(' ');
    (rest.is_empty() || key.is_some_and(|k| k.len() == 16 && k.bytes().all(|b| b.is_ascii_hexdigit()))).then_some(name)
}

/// Give each body its look back, one call per distinct look.
fn assign<H: Host>(h: &mut H, bodies: Vec<(String, Look)>) -> Result<(), H::Error> {
    let mut by_look: BTreeMap<String, (Look, Vec<String>)> = BTreeMap::new();
    for (body, look) in bodies {
        by_look.entry(look.as_ref().map(Value::to_string).unwrap_or_default()).or_insert_with(|| (look, Vec::new())).1.push(body);
    }
    for (look, bodies) in by_look.into_values() {
        let mut args = json!({"bodies": bodies});
        if let Some(look) = look {
            for key in ["color", "opacity", "name", "pbr"] {
                if let Some(v) = look.get(key).filter(|v| **v != json!("")) {
                    args[key] = v.clone();
                }
            }
        }
        h.run("appearance.assign", args)?;
    }
    Ok(())
}

/// A pattern or mirror copy follows its original's look. Only selected bodies may change, so put
/// back any other body that did.
fn keep_others<H: Host>(h: &mut H, bodies: &[String], before: &Map<String, Value>) -> Result<(), H::Error> {
    let after = looks(h)?;
    let names: BTreeSet<&String> = before.keys().chain(after.keys()).filter(|n| bodies.binary_search(n).is_err()).collect();
    let moved = names.into_iter().filter(|n| before.get(*n) != after.get(*n));
    assign(h, moved.map(|n| (n.clone(), before.get(n).cloned())).collect())
}
