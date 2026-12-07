use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lenguaje {
    C,
    Tiny,
    Python,
    Ruby,
    Html,
}

impl Lenguaje {
    pub fn from_str(s: &str) -> Self {
        match s.trim().to_lowercase().as_str() {
            "indomito" | "c" | "txt" => Lenguaje::C,
            "tiny" | "tny" => Lenguaje::Tiny,
            "python" | "py" => Lenguaje::Python,
            "ruby" | "rb" => Lenguaje::Ruby,
            "html" | "htm" => Lenguaje::Html,
            _ => Lenguaje::C,
        }
    }

    pub fn from_extension(filename: &str) -> Self {
        let lower = filename.trim().to_lowercase();
        if lower.ends_with(".indomito") {
            Lenguaje::C
        } else if lower.ends_with(".tny") {
            Lenguaje::Tiny
        } else if lower.ends_with(".py") {
            Lenguaje::Python
        } else if lower.ends_with(".rb") {
            Lenguaje::Ruby
        } else if lower.ends_with(".html") || lower.ends_with(".htm") {
            Lenguaje::Html
        } else {
            Lenguaje::C
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Lenguaje::C => "c",
            Lenguaje::Tiny => "tiny",
            Lenguaje::Python => "python",
            Lenguaje::Ruby => "ruby",
            Lenguaje::Html => "html",
        }
    }
}
