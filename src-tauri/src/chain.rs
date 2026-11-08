//! Macros that run other macros: finding everything a macro calls, refusing chains that
//! cannot run (a callee that no longer exists, a macro that ends up running itself, or
//! nesting deeper than `MAX_DEPTH`), and finding who calls a macro before it is deleted.
//!
//! Checks cover skipped steps too, so turning a step back on can never create a cycle.

use crate::model::{Action, Macro, Step};

/// How many macros deep a chain may call: the macro you run plus this many below it.
pub const MAX_DEPTH: usize = 8;

/// Ids of the macros `steps` call directly, in reading order, including skipped steps
/// and steps inside loops.
pub fn direct_callees(steps: &[Step]) -> Vec<&str> {
    fn walk<'a>(steps: &'a [Step], out: &mut Vec<&'a str>) {
        for s in steps {
            match &s.action {
                Action::Call { macro_id } => {
                    if !out.contains(&macro_id.as_str()) {
                        out.push(macro_id);
                    }
                }
                Action::Repeat { steps, .. } => walk(steps, out),
                _ => {}
            }
        }
    }
    let mut out = Vec::new();
    walk(steps, &mut out);
    out
}

/// Every macro `root` runs, directly or through other macros, each once, in the order
/// they are first reached. `lookup` reads the saved library; `root` itself is used for
/// its own id, so unsaved edits to the macro being run or saved are what gets checked.
pub fn resolve(root: &Macro, lookup: impl Fn(&str) -> Option<Macro>) -> Result<Vec<Macro>, String> {
    let mut found: Vec<Macro> = Vec::new();
    let mut path: Vec<(String, String)> = vec![(root.id.clone(), root.name.clone())];
    visit(root, &lookup, &mut path, &mut found, &root.id)?;
    Ok(found)
}

fn visit(
    m: &Macro,
    lookup: &impl Fn(&str) -> Option<Macro>,
    path: &mut Vec<(String, String)>,
    found: &mut Vec<Macro>,
    root_id: &str,
) -> Result<(), String> {
    for id in direct_callees(&m.steps) {
        if let Some(start) = path.iter().position(|(p, _)| p == id) {
            let loop_names: Vec<String> = path[start..].iter().map(|(_, n)| format!("“{n}”")).collect();
            return Err(format!(
                "{} → “{}”: a macro cannot run itself, even through another macro. Remove one of these Run macro steps.",
                loop_names.join(" → "),
                path[start].1
            ));
        }
        if path.len() >= MAX_DEPTH {
            let names: Vec<String> = path.iter().map(|(_, n)| format!("“{n}”")).collect();
            return Err(format!(
                "{}: macros can run other macros at most {MAX_DEPTH} deep. Run some of these from a higher macro instead.",
                names.join(" → ")
            ));
        }
        let callee = if id == root_id { None } else { lookup(id) };
        let Some(callee) = callee else {
            return Err(format!("“{}” runs a macro that no longer exists. Remove that step or pick another macro.", m.name));
        };
        path.push((callee.id.clone(), callee.name.clone()));
        visit(&callee, lookup, path, found, root_id)?;
        path.pop();
        if !found.iter().any(|f| f.id == callee.id) {
            found.push(callee);
        }
    }
    Ok(())
}

/// Names of the macros in `library` that run `id` directly, sorted, for refusing a delete.
pub fn callers<'a>(id: &str, library: impl IntoIterator<Item = &'a Macro>) -> Vec<String> {
    let mut names: Vec<String> =
        library.into_iter().filter(|m| m.id != id && direct_callees(&m.steps).contains(&id)).map(|m| m.name.clone()).collect();
    names.sort();
    names
}

/// The error for deleting a macro that others still run, or `None` if nothing runs it.
pub fn delete_blocked<'a>(id: &str, name: &str, library: impl IntoIterator<Item = &'a Macro>) -> Option<String> {
    let names = callers(id, library);
    if names.is_empty() {
        return None;
    }
    let list: Vec<String> = names.iter().map(|n| format!("“{n}”")).collect();
    Some(format!("“{name}” is run by {}. Remove those Run macro steps first.", list.join(", ")))
}

/// Point every Run macro step at a new id, for imports where every macro gets a fresh id.
pub fn remap_calls(steps: &mut [Step], new_id: &impl Fn(&str) -> Option<String>) {
    for s in steps {
        match &mut s.action {
            Action::Call { macro_id } => {
                if let Some(id) = new_id(macro_id) {
                    *macro_id = id;
                }
            }
            Action::Repeat { steps, .. } => remap_calls(steps, new_id),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn call(id: &str) -> Step {
        Step::new(format!("c-{id}"), Action::Call { macro_id: id.into() })
    }

    fn mac(id: &str, steps: Vec<Step>) -> Macro {
        Macro { id: id.into(), name: id.to_uppercase(), steps, repeat: 1, speed: 1.0, hotkey: None, created: 0, updated: 0 }
    }

    fn lib(macros: &[Macro]) -> HashMap<String, Macro> {
        macros.iter().map(|m| (m.id.clone(), m.clone())).collect()
    }

    #[test]
    fn resolves_every_callee_once_through_loops_and_skipped_steps() {
        let mut skipped = call("c");
        skipped.enabled = false;
        let library = lib(&[
            mac("b", vec![call("c")]),
            mac("c", vec![]),
            mac("d", vec![Step::new("r", Action::Repeat { times: 2, steps: vec![call("c")] })]),
        ]);
        let root = mac("a", vec![call("b"), skipped, call("d"), call("b")]);
        let found = resolve(&root, |id| library.get(id).cloned()).unwrap();
        let ids: Vec<&str> = found.iter().map(|m| m.id.as_str()).collect();
        assert_eq!(ids, vec!["c", "b", "d"]);
    }

    #[test]
    fn refuses_a_missing_callee_by_name() {
        let root = mac("a", vec![call("gone")]);
        let err = resolve(&root, |_| None).unwrap_err();
        assert!(err.contains("“A” runs a macro that no longer exists"), "{err}");
    }

    #[test]
    fn refuses_cycles_including_through_the_unsaved_root() {
        // Saved B runs A; the edited A now runs B.
        let library = lib(&[mac("b", vec![call("a")]), mac("a", vec![])]);
        let root = mac("a", vec![call("b")]);
        let err = resolve(&root, |id| library.get(id).cloned()).unwrap_err();
        assert!(err.starts_with("“A” → “B” → “A”"), "{err}");

        let selfish = mac("a", vec![call("a")]);
        assert!(resolve(&selfish, |_| None).unwrap_err().starts_with("“A” → “A”"));
    }

    #[test]
    fn refuses_chains_deeper_than_the_limit() {
        let ids: Vec<String> = (0..=MAX_DEPTH).map(|i| format!("m{i}")).collect();
        let macros: Vec<Macro> =
            ids.iter().enumerate().map(|(i, id)| mac(id, ids.get(i + 1).map(|next| vec![call(next)]).unwrap_or_default())).collect();
        let library = lib(&macros);
        // Exactly MAX_DEPTH macros deep is allowed.
        assert!(resolve(&macros[1], |id| library.get(id).cloned()).is_ok());
        let err = resolve(&macros[0], |id| library.get(id).cloned()).unwrap_err();
        assert!(err.contains(&format!("at most {MAX_DEPTH} deep")), "{err}");
    }

    #[test]
    fn delete_is_blocked_while_another_macro_runs_it() {
        let library = [mac("a", vec![call("c")]), mac("b", vec![call("c")]), mac("c", vec![call("c")])];
        assert_eq!(delete_blocked("c", "C", &library).unwrap(), "“C” is run by “A”, “B”. Remove those Run macro steps first.");
        assert_eq!(delete_blocked("a", "A", &library), None);
    }
}
