//! Renders the Lua config table returned to clients.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A quoted string, e.g. an id the client only needs by name.
    Plain,
    /// A RemoteEvent instance path in the event folder.
    Remote,
    /// A RemoteFunction instance path in the function folder.
    Function,
}

#[derive(Debug)]
pub struct Field {
    pub name: &'static str,
    pub value: Option<String>,
    pub kind: Kind,
}

impl Field {
    pub fn plain(name: &'static str, value: impl Into<Option<String>>) -> Self {
        Self { name, value: value.into(), kind: Kind::Plain }
    }

    pub fn remote(name: &'static str, value: impl Into<Option<String>>) -> Self {
        Self { name, value: value.into(), kind: Kind::Remote }
    }

    pub fn function(name: &'static str, value: impl Into<Option<String>>) -> Self {
        Self { name, value: value.into(), kind: Kind::Function }
    }
}

/// Folder names under ReplicatedStorage, read from globalNetworking.
#[derive(Debug, Default)]
pub struct Folders {
    pub event: Option<String>,
    pub function: Option<String>,
}

fn instance_path(folder: Option<&str>, id: Option<&str>) -> String {
    match (folder, id) {
        (Some(folder), Some(id)) if !folder.is_empty() && !id.is_empty() => {
            format!(r#"game:GetService("ReplicatedStorage")["{folder}"]["{id}"]"#)
        }
        _ => "nil".to_owned(),
    }
}

/// A Lua string literal. Escapes the same characters the Python version did.
pub fn lua_string(value: Option<&str>) -> String {
    let Some(value) = value else { return "nil".to_owned() };
    let escaped = value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\t', "\\t");
    format!("\"{escaped}\"")
}

pub fn make_field(field: &Field, folders: &Folders) -> String {
    let value = field.value.as_deref();
    let rendered = match field.kind {
        // an already-built instance path (the weather path) passes through
        Kind::Remote | Kind::Function if value.is_some_and(|v| v.starts_with("game")) => {
            value.unwrap().to_owned()
        }
        Kind::Remote => instance_path(folders.event.as_deref(), value),
        Kind::Function => instance_path(folders.function.as_deref(), value),
        Kind::Plain => lua_string(value),
    };
    format!("    {} = {rendered},", field.name)
}

pub fn make_table(fields: &[Field], folders: &Folders) -> String {
    let mut lines = vec!["return {".to_owned(), String::new()];
    lines.extend(fields.iter().map(|f| make_field(f, folders)));
    lines.push("}".to_owned());
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folders() -> Folders {
        Folders { event: Some("Evt".into()), function: Some("Fnc".into()) }
    }

    #[test]
    fn fields() {
        let f = folders();
        assert_eq!(
            make_field(&Field::function("Example", "abc".to_owned()), &f),
            r#"    Example = game:GetService("ReplicatedStorage")["Fnc"]["abc"],"#
        );
        assert_eq!(
            make_field(&Field::remote("R", "xyz".to_owned()), &f),
            r#"    R = game:GetService("ReplicatedStorage")["Evt"]["xyz"],"#
        );
        assert_eq!(make_field(&Field::remote("R", None), &f), "    R = nil,");
        assert_eq!(make_field(&Field::remote("R", "x".to_owned()), &Folders::default()), "    R = nil,");
        assert_eq!(
            make_field(&Field::remote("W", r#"game:GetService("ReplicatedStorage")["a"]"#.to_owned()), &f),
            r#"    W = game:GetService("ReplicatedStorage")["a"],"#
        );
        assert_eq!(
            make_field(&Field::plain("P", "a\"b\\c\nd\te".to_owned()), &f),
            r#"    P = "a\"b\\c\nd\te","#
        );
        assert_eq!(make_field(&Field::plain("P", None), &f), "    P = nil,");
    }

    #[test]
    fn table() {
        let out = make_table(
            &[Field::remote("RemoteValue", "xyz".to_owned()), Field::function("FunctionValue", "abc".to_owned())],
            &folders(),
        );
        assert_eq!(
            out,
            "return {\n\n    RemoteValue = game:GetService(\"ReplicatedStorage\")[\"Evt\"][\"xyz\"],\n    FunctionValue = game:GetService(\"ReplicatedStorage\")[\"Fnc\"][\"abc\"],\n}"
        );
    }
}
