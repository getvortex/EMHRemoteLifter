//! Regex helpers that find remote ids, folder names and component ids in
//! medal's decompiled output.

use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;

macro_rules! regex {
    ($pattern:expr) => {{
        static RE: LazyLock<Regex> = LazyLock::new(|| Regex::new($pattern).unwrap());
        &*RE
    }};
}

const CALL: &str = r#"([A-Za-z_]\w*)\s*\["([\w-]+)"\]\s*\("#;
const FIRE: &str = r#"([A-Za-z_]\w*)\s*\["([\w-]+)"\]\s*:\s*fire\s*\("#;
const BROADCAST: &str = r#"([A-Za-z_]\w*)\s*\["([\w-]+)"\]\s*:\s*broadcast\s*\("#;
const CONNECT: &str = r#"([A-Za-z_]\w*)\s*\["([\w-]+)"\]\s*:\s*connect\s*\("#;

/// Patterns for remotes the client sends on.
static SEND_PATTERNS: LazyLock<[Regex; 3]> =
    LazyLock::new(|| [CALL, FIRE, BROADCAST].map(|p| Regex::new(p).unwrap()));

/// Send patterns plus `:connect(`, in the order `get_all_remotes` scans them.
static ALL_PATTERNS: LazyLock<[Regex; 4]> =
    LazyLock::new(|| [CALL, FIRE, BROADCAST, CONNECT].map(|p| Regex::new(p).unwrap()));

fn first_group(re: &Regex, text: &str) -> Option<String> {
    re.captures(text).map(|c| c[1].to_owned())
}

/// The 3-character RemoteEvent folder name, from `createEvent("Abc")`.
pub fn event_folder(text: &str) -> Option<String> {
    first_group(regex!(r#"createEvent\s*\(\s*"(\w{3})"\s*\)"#), text)
}

/// The 3-character RemoteFunction folder name, from `createFunction("Abc")`.
pub fn function_folder(text: &str) -> Option<String> {
    first_group(regex!(r#"createFunction\s*\(\s*"(\w{3})"\s*\)"#), text)
}

/// The first remote the script calls, fires or broadcasts on.
pub fn get_remote(text: &str) -> Option<String> {
    let mut first: Option<(usize, &str)> = None;
    for re in SEND_PATTERNS.iter() {
        if let Some(c) = re.captures(text) {
            let start = c.get(0).unwrap().start();
            // strict `<`: on a tie the earlier pattern wins
            if first.is_none_or(|(best, _)| start < best) {
                first = Some((start, c.get(2).unwrap().as_str()));
            }
        }
    }
    first.map(|(_, id)| id.to_owned())
}

/// The first remote the script `:connect(`s to.
pub fn get_connect_remote(text: &str) -> Option<String> {
    first_group(
        regex!(r#"[A-Za-z_]\w*\s*\["([\w-]+)"\]\s*:\s*connect\s*\("#),
        text,
    )
}

/// Every distinct remote id in the script, sorted by position.
///
/// Patterns are scanned in a fixed order and each id keeps the position of the
/// first pattern that found it, not necessarily its earliest occurrence. The
/// indexes used in `remotes.rs` depend on this ordering.
pub fn get_all_remotes(text: &str) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut matches = Vec::new();
    for re in ALL_PATTERNS.iter() {
        for c in re.captures_iter(text) {
            let id = c.get(2).unwrap().as_str();
            if seen.insert(id) {
                matches.push((c.get(0).unwrap().start(), id));
            }
        }
    }
    matches.sort_by_key(|&(start, _)| start); // stable
    matches.into_iter().map(|(_, id)| id.to_owned()).collect()
}

/// Every distinct GUID-shaped id read from a table (`x["<guid>"]`), in order
/// of first appearance. Unlike `get_all_remotes` it also sees remotes stored
/// in a local first or used with methods like `:predict(`.
pub fn get_all_references(text: &str) -> Vec<String> {
    let re = regex!(r#"[A-Za-z_]\w*\s*\["([0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12})"\]"#);
    let mut seen = HashSet::new();
    re.captures_iter(text)
        .map(|c| c.get(1).unwrap().as_str())
        .filter(|id| seen.insert(*id))
        .map(str::to_owned)
        .collect()
}

/// Every distinct ClientFunctions id the script calls, sorted by position.
pub fn get_all_functions(text: &str) -> Vec<String> {
    let mut aliases = vec!["ClientFunctions".to_owned()];
    let alias_re = regex!(r#"(?s)([A-Za-z_]\w*)\s*=\s*RuntimeLib\.import\(.*?\.ClientFunctions"#);
    for c in alias_re.captures_iter(text) {
        if !aliases.iter().any(|a| a == &c[1]) {
            aliases.push(c[1].to_owned());
        }
    }

    let mut seen = HashSet::new();
    let mut matches = Vec::new();
    for alias in &aliases {
        let re = Regex::new(&format!(r#"{}\s*\["([\w-]+)"\]\s*\("#, regex::escape(alias))).unwrap();
        for c in re.captures_iter(text) {
            let id = c.get(1).unwrap();
            if seen.insert(id.as_str()) {
                matches.push((c.get(0).unwrap().start(), id.as_str()));
            }
        }
    }

    if matches.is_empty() && text.contains("ClientFunctions") {
        for c in regex!(r#"\["([\w-]+)"\]\s*\("#).captures_iter(text) {
            let id = c.get(1).unwrap();
            if seen.insert(id.as_str()) {
                matches.push((c.get(0).unwrap().start(), id.as_str()));
            }
        }
    }

    matches.sort_by_key(|&(start, _)| start);
    matches.into_iter().map(|(_, id)| id.to_owned()).collect()
}

/// The 3-character component id from the first line containing
/// `"identifier", "Abc"`.
pub fn search_component(text: &str) -> Option<String> {
    let re = regex!(r#""identifier",\s*"(\w{3})""#);
    // same line breaks as Python's str.splitlines()
    text.split(|c| {
        matches!(
            c,
            '\n' | '\r' | '\x0b' | '\x0c' | '\x1c' | '\x1d' | '\x1e' | '\u{85}' | '\u{2028}' | '\u{2029}'
        )
    })
    .find_map(|line| first_group(re, line))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folders() {
        let text = r#"local a = createEvent("AbC") local b = createFunction( "x_1" )"#;
        assert_eq!(event_folder(text).as_deref(), Some("AbC"));
        assert_eq!(function_folder(text).as_deref(), Some("x_1"));
        assert_eq!(event_folder(r#"createEvent("Abcd")"#), None);
    }

    #[test]
    fn get_remote_picks_earliest_send() {
        let text = r#"
            v1["conn-1"]:connect(function() end)
            v2["fire-1"]:fire(x)
            v3["call-1"](y)
        "#;
        assert_eq!(get_remote(text).as_deref(), Some("fire-1"));
        assert_eq!(get_connect_remote(text).as_deref(), Some("conn-1"));
        assert_eq!(get_remote("nothing here"), None);
    }

    #[test]
    fn get_all_remotes_keeps_first_pattern_position() {
        // "dup" is called late but connected early: it keeps the CALL position
        let text = r#"
            u1["dup"]:connect(f)
            u2["a"](1)
            u3["b"]:broadcast(2)
            u4["dup"](3)
        "#;
        assert_eq!(get_all_remotes(text), ["a", "b", "dup"]);
    }

    #[test]
    fn get_all_functions_uses_aliases_then_fallback() {
        let text = r#"
            local u5 = RuntimeLib.import(script, x).ClientFunctions
            u5["req-1"](a)
            ClientFunctions["join-1"](b)
            u5["req-1"](c)
        "#;
        assert_eq!(get_all_functions(text), ["req-1", "join-1"]);

        let fallback = r#"-- ClientFunctions
            local t = x  t["one"](1)  t["two"](2)"#;
        assert_eq!(get_all_functions(fallback), ["one", "two"]);
        assert!(get_all_functions(r#"t["one"](1)"#).is_empty());
    }

    #[test]
    fn get_all_references_sees_any_access() {
        let a = "0000000a-0000-0000-0000-000000000000";
        let b = "0000000b-0000-0000-0000-000000000000";
        let text = format!(
            r#"local v = u2["{a}"] u3["{b}"]:predict(p) u2["{a}"](1) u4["not-a-guid"](2)"#
        );
        assert_eq!(get_all_references(&text), [a, b]);
    }

    #[test]
    fn search_component_is_line_based() {
        let text = "foo(\"identifier\",\n \"Abc\")\nbar(\"identifier\", \"Xyz\")";
        assert_eq!(search_component(text).as_deref(), Some("Xyz"));
        assert_eq!(search_component("nope"), None);
    }
}
