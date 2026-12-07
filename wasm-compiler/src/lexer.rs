use serde::{Serialize, Deserialize};
use regex::Regex;
use lazy_static::lazy_static;
use crate::lang::Lenguaje;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Token {
    pub linea: usize,
    pub col: usize,
    pub tipo: String,
    pub lexema: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LexError {
    pub linea: usize,
    pub col: usize,
    pub tipo: String,
    pub lexema: String,
    pub msg: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LexerResult {
    pub success: bool,
    pub tokens: Vec<Token>,
    pub errores: Vec<LexError>,
}

lazy_static! {
    static ref PATRONES_C: Vec<(&'static str, Regex)> = vec![
        ("COM_MULTI", Regex::new(r"(?s)^\/\*.*?\*\/").unwrap()),
        ("COM_SIMPLE", Regex::new(r"^\/\/[^\n]*").unwrap()),
        ("PREPROCESADOR", Regex::new(r"^#\s*(?:include|define)[^\n]*").unwrap()),
        ("RESERVADA", Regex::new(r"^(if|else|end|do|while|for|switch|case|default|break|continue|return|void|int|float|double|bool|char|main|cin|cout|printf|scanf|real|then|until|true|false)\b").unwrap()),
        ("ID", Regex::new(r"^[a-zA-Z_][a-zA-Z0-9_]*").unwrap()),
        ("NUM_REAL", Regex::new(r"^[0-9]+\.[0-9]+").unwrap()),
        ("ERR_NUM", Regex::new(r"^[0-9]+\.").unwrap()),
        ("NUM_ENTERO", Regex::new(r"^[0-9]+").unwrap()),
        ("OP_RELACIONAL", Regex::new(r"^(<\s*<|>\s*>|<\s*=|>\s*=|!\s*=|=\s*=|<|>)").unwrap()),
        ("OP_LOGICO", Regex::new(r"^(&\s*&|\|\s*\||!)").unwrap()),
        ("ASIGNACION", Regex::new(r"^(\+=|-=|\*=|\/=|=)").unwrap()),
        ("OP_ARITMETICO", Regex::new(r"^(\+[ \t]*\+|-[ \t]*-|\+|-|\*|\/|%|\^)").unwrap()),
        ("CADENA", Regex::new(r#"^"(?:\\.|[^"\\])*""#).unwrap()),
        ("CARACTER", Regex::new(r"^'[^']*'").unwrap()),
        ("SIMBOLO", Regex::new(r#"^(\(|\)|\[|\]|\{|\}|,|;|"|'|\.|#|:|&)"#).unwrap()),
    ];

    static ref PATRONES_TINY: Vec<(&'static str, Regex)> = vec![
        ("COM_MULTI", Regex::new(r"(?s)^\{[^}]*\}").unwrap()),
        ("ERR_COM", Regex::new(r"(?s)^\{[^}]*$").unwrap()),
        ("RESERVADA", Regex::new(r"^(if|then|else|end|repeat|until|read|write)\b").unwrap()),
        ("ID", Regex::new(r"^[a-zA-Z_][a-zA-Z0-9_]*").unwrap()),
        ("NUM_REAL", Regex::new(r"^[0-9]+\.[0-9]+").unwrap()),
        ("ERR_NUM", Regex::new(r"^[0-9]+\.").unwrap()),
        ("NUM_ENTERO", Regex::new(r"^[0-9]+").unwrap()),
        ("ASIGNACION", Regex::new(r"^:=").unwrap()),
        ("OP_RELACIONAL", Regex::new(r"^(<|=)").unwrap()),
        ("OP_ARITMETICO", Regex::new(r"^(\+|-|\*|\/)").unwrap()),
        ("SIMBOLO", Regex::new(r"^(\(|\)|;)").unwrap()),
    ];

    static ref PATRONES_PYTHON: Vec<(&'static str, Regex)> = vec![
        ("COM_SIMPLE", Regex::new(r"^#[^\n]*").unwrap()),
        ("CADENA", Regex::new(r#"^(?s)(""".*?"""|'''.*?'''|"[^"\n]*"|'[^'\n]*')"#).unwrap()),
        ("RESERVADA", Regex::new(r"^(def|if|elif|else|while|for|in|range|return|print|input|True|False|and|or|not|int|float|str|bool|pass|break|continue)\b").unwrap()),
        ("ID", Regex::new(r"^[a-zA-Z_][a-zA-Z0-9_]*").unwrap()),
        ("NUM_REAL", Regex::new(r"^[0-9]+\.[0-9]+").unwrap()),
        ("ERR_NUM", Regex::new(r"^[0-9]+\.").unwrap()),
        ("NUM_ENTERO", Regex::new(r"^[0-9]+").unwrap()),
        ("OP_RELACIONAL", Regex::new(r"^(==|!=|<=|>=|<|>)").unwrap()),
        ("ASIGNACION", Regex::new(r"^(\+=|-=|\*=|\/=|=)").unwrap()),
        ("OP_ARITMETICO", Regex::new(r"^(\*\*|\/\/|\+|-|\*|\/|%)").unwrap()),
        ("SIMBOLO", Regex::new(r"^(\(|\)|\[|\]|\{|\}|,|:|\.)").unwrap()),
    ];

    static ref PATRONES_RUBY: Vec<(&'static str, Regex)> = vec![
        ("COM_SIMPLE", Regex::new(r"^#[^\n]*").unwrap()),
        ("CADENA", Regex::new(r#"^("[^"\n]*"|'[^'\n]*')"#).unwrap()),
        ("SIMBOLO_RUBY", Regex::new(r"^:[a-zA-Z_][a-zA-Z0-9_]*[?!]?").unwrap()),
        ("SIGIL_CLASE", Regex::new(r"^@@[a-zA-Z_][a-zA-Z0-9_]*").unwrap()),
        ("SIGIL_INSTANCIA", Regex::new(r"^@[a-zA-Z_][a-zA-Z0-9_]*").unwrap()),
        ("SIGIL_GLOBAL", Regex::new(r"^\$[a-zA-Z_][a-zA-Z0-9_]*").unwrap()),
        ("RESERVADA", Regex::new(r"^(def|end|if|elsif|else|unless|while|until|for|in|do|case|when|class|module|return|yield|break|next|puts|print|gets|true|false|nil|and|or|not|require|include|attr_reader|attr_writer|attr_accessor|super|private|protected|public|then|begin|rescue|ensure)\b").unwrap()),
        ("CONSTANTE", Regex::new(r"^[A-Z][a-zA-Z0-9_]*").unwrap()),
        ("ID", Regex::new(r"^[a-z_][a-zA-Z0-9_]*[?!]?").unwrap()),
        ("NUM_REAL", Regex::new(r"^[0-9]+\.[0-9]+").unwrap()),
        ("ERR_NUM", Regex::new(r"^[0-9]+\.").unwrap()),
        ("NUM_ENTERO", Regex::new(r"^[0-9]+").unwrap()),
        ("OP_RELACIONAL", Regex::new(r"^(<=>|===|==|!=|<=|>=|<|>)").unwrap()),
        ("OP_LOGICO", Regex::new(r"^(&&|\|\||!)").unwrap()),
        ("ASIGNACION", Regex::new(r"^(\+=|-=|\*=|\/=|=)").unwrap()),
        ("OP_ARITMETICO", Regex::new(r"^(\*\*|<<|\+|-|\*|\/|%)").unwrap()),
        ("RANGO", Regex::new(r"^(\.\.\.|\.\.)").unwrap()),
        ("SIMBOLO", Regex::new(r"^=>").unwrap()),
        ("SIMBOLO", Regex::new(r"^(\(|\)|\[|\]|\{|\}|,|:|;|\.|=>|\||&)").unwrap()),
    ];

    static ref PATRONES_HTML: Vec<(&'static str, Regex)> = vec![
        ("COM_MULTI", Regex::new(r"(?s)^<!--.*?-->").unwrap()),
        ("DOCTYPE", Regex::new(r"(?i)^<!DOCTYPE[^>]*>").unwrap()),
        ("TAG_CLOSE", Regex::new(r"^</[a-zA-Z][a-zA-Z0-9:-]*\s*>").unwrap()),
        ("TAG_SELF", Regex::new(r#"(?s)^<[a-zA-Z][a-zA-Z0-9:-]*(?:\s+(?:"[^"]*"|'[^']*'|[^>"'/]))*\s*/>"#).unwrap()),
        ("TAG_OPEN", Regex::new(r#"(?s)^<[a-zA-Z][a-zA-Z0-9:-]*(?:\s+(?:"[^"]*"|'[^']*'|[^>"']))*>"#).unwrap()),
        ("TEXT", Regex::new(r"^[^<]+").unwrap()),
    ];

    static ref ESPACIOS: Regex = Regex::new(r"^(\s+)").unwrap();
}

pub fn analizar(codigo: &str) -> LexerResult {
    analizar_con_lenguaje(codigo, Lenguaje::C)
}

pub fn analizar_con_lenguaje(codigo: &str, lang: Lenguaje) -> LexerResult {
    match lang {
        Lenguaje::C => analizar_regex(codigo, &PATRONES_C, true),
        Lenguaje::Tiny => analizar_regex(codigo, &PATRONES_TINY, false),
        Lenguaje::Python => analizar_python(codigo),
        Lenguaje::Ruby => analizar_ruby(codigo),
        Lenguaje::Html => analizar_html(codigo),
    }
}

fn avanzar_posicion(texto: &str, linea: &mut usize, col: &mut usize) {
    let saltos = texto.matches('\n').count();
    if saltos > 0 {
        *linea += saltos;
        let ultimo_salto = texto.rfind('\n').unwrap();
        let texto_despues = &texto[ultimo_salto + 1..];
        *col = texto_despues.chars().count() + 1;
    } else {
        *col += texto.chars().count();
    }
}

fn analizar_regex(codigo: &str, patrones: &[(&'static str, Regex)], compactar_ops: bool) -> LexerResult {
    let mut tokens = Vec::new();
    let mut errores = Vec::new();
    let mut offset = 0;
    let mut linea_actual = 1;
    let mut col_actual = 1;
    let longitud = codigo.len();

    while offset < longitud {
        let subcadena = &codigo[offset..];

        if let Some(captures) = ESPACIOS.captures(subcadena) {
            let espacios = captures.get(1).unwrap().as_str();
            avanzar_posicion(espacios, &mut linea_actual, &mut col_actual);
            offset += espacios.len();
            continue;
        }

        let mut matched = false;
        for (tipo, regex) in patrones.iter() {
            if let Some(mat) = regex.find(subcadena) {
                let lexema_original = mat.as_str();
                let mut lexema_mostrar = lexema_original.to_string();

                if compactar_ops && (*tipo == "OP_RELACIONAL" || *tipo == "OP_LOGICO" || *tipo == "OP_ARITMETICO") {
                    lexema_mostrar = lexema_original.replace(char::is_whitespace, "");
                }

                if *tipo == "ERR_NUM" {
                    errores.push(LexError {
                        linea: linea_actual,
                        col: col_actual,
                        tipo: "ERROR_LÉXICO".to_string(),
                        lexema: lexema_mostrar,
                        msg: "Número malformado".to_string(),
                    });
                } else if *tipo == "ERR_COM" {
                    errores.push(LexError {
                        linea: linea_actual,
                        col: col_actual,
                        tipo: "ERROR_LÉXICO".to_string(),
                        lexema: "{".to_string(),
                        msg: "Comentario sin cerrar '}'".to_string(),
                    });
                } else if *tipo != "COM_MULTI" && *tipo != "COM_SIMPLE" && *tipo != "PREPROCESADOR" {
                    tokens.push(Token {
                        linea: linea_actual,
                        col: col_actual,
                        tipo: tipo.to_string(),
                        lexema: lexema_mostrar,
                    });
                }

                avanzar_posicion(lexema_original, &mut linea_actual, &mut col_actual);
                offset += lexema_original.len();
                matched = true;
                break;
            }
        }

        if !matched && offset < longitud {
            let char_error = subcadena.chars().next().unwrap();
            errores.push(LexError {
                linea: linea_actual,
                col: col_actual,
                tipo: "ERROR_LÉXICO".to_string(),
                lexema: char_error.to_string(),
                msg: "Carácter inválido no reconocido".to_string(),
            });
            col_actual += 1;
            offset += char_error.len_utf8();
        }
    }

    tokens.push(Token {
        linea: linea_actual,
        col: col_actual,
        tipo: "EOF".to_string(),
        lexema: "EOF".to_string(),
    });

    LexerResult {
        success: errores.is_empty(),
        tokens,
        errores,
    }
}

fn analizar_python(codigo: &str) -> LexerResult {
    let mut tokens = Vec::new();
    let mut errores = Vec::new();
    let mut indent_stack: Vec<usize> = vec![0];

    let lines: Vec<&str> = codigo.split('\n').collect();
    for (idx, raw_line) in lines.iter().enumerate() {
        let linea_num = idx + 1;
        let line = raw_line.trim_end_matches('\r');
        let trimmed = line.trim();

        // Ignorar líneas vacías o solo comentario
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }

        // Calcular indentación (espacios = 1, tab = 4)
        let mut indent = 0;
        let mut byte_idx = 0;
        for ch in line.chars() {
            if ch == ' ' {
                indent += 1;
                byte_idx += 1;
            } else if ch == '\t' {
                indent += 4;
                byte_idx += 1;
            } else {
                break;
            }
        }

        let current_indent = *indent_stack.last().unwrap_or(&0);
        if indent > current_indent {
            indent_stack.push(indent);
            tokens.push(Token {
                linea: linea_num,
                col: 1,
                tipo: "INDENT".to_string(),
                lexema: "INDENT".to_string(),
            });
        } else {
            while indent < *indent_stack.last().unwrap_or(&0) {
                indent_stack.pop();
                tokens.push(Token {
                    linea: linea_num,
                    col: 1,
                    tipo: "DEDENT".to_string(),
                    lexema: "DEDENT".to_string(),
                });
            }
            if indent != *indent_stack.last().unwrap_or(&0) {
                errores.push(LexError {
                    linea: linea_num,
                    col: 1,
                    tipo: "ERROR_LÉXICO".to_string(),
                    lexema: "indent".to_string(),
                    msg: "Error de indentación en Python".to_string(),
                });
            }
        }

        let mut offset = byte_idx;
        let mut col = byte_idx + 1;
        while offset < line.len() {
            let sub = &line[offset..];
            if sub.starts_with(' ') || sub.starts_with('\t') {
                offset += 1;
                col += 1;
                continue;
            }

            let mut matched = false;
            for (tipo, regex) in PATRONES_PYTHON.iter() {
                if let Some(mat) = regex.find(sub) {
                    let lex = mat.as_str();
                    if *tipo == "ERR_NUM" {
                        errores.push(LexError {
                            linea: linea_num,
                            col,
                            tipo: "ERROR_LÉXICO".to_string(),
                            lexema: lex.to_string(),
                            msg: "Número malformado".to_string(),
                        });
                    } else if *tipo != "COM_SIMPLE" {
                        tokens.push(Token {
                            linea: linea_num,
                            col,
                            tipo: tipo.to_string(),
                            lexema: lex.to_string(),
                        });
                    }
                    col += lex.chars().count();
                    offset += lex.len();
                    matched = true;
                    break;
                }
            }

            if !matched {
                let ch = sub.chars().next().unwrap();
                errores.push(LexError {
                    linea: linea_num,
                    col,
                    tipo: "ERROR_LÉXICO".to_string(),
                    lexema: ch.to_string(),
                    msg: "Carácter inválido no reconocido".to_string(),
                });
                col += 1;
                offset += ch.len_utf8();
            }
        }

        tokens.push(Token {
            linea: linea_num,
            col,
            tipo: "NEWLINE".to_string(),
            lexema: "\\n".to_string(),
        });
    }

    let last_line = lines.len().max(1);
    while indent_stack.len() > 1 {
        indent_stack.pop();
        tokens.push(Token {
            linea: last_line,
            col: 1,
            tipo: "DEDENT".to_string(),
            lexema: "DEDENT".to_string(),
        });
    }

    tokens.push(Token {
        linea: last_line,
        col: 1,
        tipo: "EOF".to_string(),
        lexema: "EOF".to_string(),
    });

    LexerResult {
        success: errores.is_empty(),
        tokens,
        errores,
    }
}

fn analizar_html(codigo: &str) -> LexerResult {
    let mut tokens = Vec::new();
    let mut errores = Vec::new();
    let mut offset = 0;
    let mut linea_actual = 1;
    let mut col_actual = 1;
    let longitud = codigo.len();

    while offset < longitud {
        let sub = &codigo[offset..];
        let mut matched = false;

        for (tipo, regex) in PATRONES_HTML.iter() {
            if let Some(mat) = regex.find(sub) {
                let lex = mat.as_str();
                if *tipo == "TEXT" {
                    let trimmed = lex.trim();
                    if !trimmed.is_empty() {
                        tokens.push(Token {
                            linea: linea_actual,
                            col: col_actual,
                            tipo: "TEXT".to_string(),
                            lexema: trimmed.to_string(),
                        });
                    }
                } else if *tipo != "COM_MULTI" {
                    tokens.push(Token {
                        linea: linea_actual,
                        col: col_actual,
                        tipo: tipo.to_string(),
                        lexema: lex.to_string(),
                    });
                }
                avanzar_posicion(lex, &mut linea_actual, &mut col_actual);
                offset += lex.len();
                matched = true;
                break;
            }
        }

        if !matched {
            let ch = sub.chars().next().unwrap();
            errores.push(LexError {
                linea: linea_actual,
                col: col_actual,
                tipo: "ERROR_LÉXICO".to_string(),
                lexema: ch.to_string(),
                msg: "Etiqueta o carácter HTML malformado".to_string(),
            });
            if ch == '\n' {
                linea_actual += 1;
                col_actual = 1;
            } else {
                col_actual += 1;
            }
            offset += ch.len_utf8();
        }
    }

    tokens.push(Token {
        linea: linea_actual,
        col: col_actual,
        tipo: "EOF".to_string(),
        lexema: "EOF".to_string(),
    });

    LexerResult {
        success: errores.is_empty(),
        tokens,
        errores,
    }
}

fn analizar_ruby(codigo: &str) -> LexerResult {
    let mut tokens = Vec::new();
    let mut errores = Vec::new();
    let mut in_multiline_comment = false;

    let lines: Vec<&str> = codigo.split('\n').collect();
    for (idx, raw_line) in lines.iter().enumerate() {
        let linea_num = idx + 1;
        let line = raw_line.trim_end_matches('\r');
        let trimmed = line.trim();

        if in_multiline_comment {
            if trimmed == "=end" || trimmed.starts_with("=end ") || trimmed.starts_with("=end\t") {
                in_multiline_comment = false;
            }
            continue;
        }
        if trimmed == "=begin" || trimmed.starts_with("=begin ") || trimmed.starts_with("=begin\t") {
            in_multiline_comment = true;
            continue;
        }

        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }

        let mut offset = 0usize;
        let mut col = 1usize;
        let mut line_has_tokens = false;

        while offset < line.len() {
            let sub = &line[offset..];
            if let Some(ch) = sub.chars().next() {
                if ch == ' ' || ch == '\t' {
                    offset += ch.len_utf8();
                    col += 1;
                    continue;
                }
            }

            let mut matched = false;
            for (tipo, regex) in PATRONES_RUBY.iter() {
                if let Some(mat) = regex.find(sub) {
                    let lex = mat.as_str();
                    if *tipo == "ERR_NUM" {
                        errores.push(LexError {
                            linea: linea_num,
                            col,
                            tipo: "ERROR_LÉXICO".to_string(),
                            lexema: lex.to_string(),
                            msg: "Número malformado en Ruby".to_string(),
                        });
                    } else if *tipo != "COM_SIMPLE" {
                        tokens.push(Token {
                            linea: linea_num,
                            col,
                            tipo: tipo.to_string(),
                            lexema: lex.to_string(),
                        });
                        line_has_tokens = true;
                    }
                    col += lex.chars().count();
                    offset += lex.len();
                    matched = true;
                    break;
                }
            }

            if !matched {
                let ch = sub.chars().next().unwrap();
                errores.push(LexError {
                    linea: linea_num,
                    col,
                    tipo: "ERROR_LÉXICO".to_string(),
                    lexema: ch.to_string(),
                    msg: "Carácter inválido no reconocido en Ruby".to_string(),
                });
                col += 1;
                offset += ch.len_utf8();
            }
        }

        if line_has_tokens {
            tokens.push(Token {
                linea: linea_num,
                col,
                tipo: "NEWLINE".to_string(),
                lexema: "\\n".to_string(),
            });
        }
    }

    if in_multiline_comment {
        errores.push(LexError {
            linea: lines.len().max(1),
            col: 1,
            tipo: "ERROR_LÉXICO".to_string(),
            lexema: "=begin".to_string(),
            msg: "Comentario multilínea '=begin' sin cierre '=end'".to_string(),
        });
    }

    let last_line = lines.len().max(1);
    tokens.push(Token {
        linea: last_line,
        col: 1,
        tipo: "EOF".to_string(),
        lexema: "EOF".to_string(),
    });

    LexerResult {
        success: errores.is_empty(),
        tokens,
        errores,
    }
}
