use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use crate::parser::AstNode;
use crate::lexer;
use crate::lang::Lenguaje;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SymbolInfo {
    pub identificador: String,
    pub tipo: String,
    pub lineas: String,
    pub location: Option<usize>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SymbolsResult {
    pub success: bool,
    pub simbolos: Vec<SymbolInfo>,
}

#[derive(Clone, Debug)]
struct SymbolRecord {
    tipo: String,
    lineas: Vec<usize>,
    location: Option<usize>,
}

/// Recorrido en Preorden sobre el AST para recolectar las declaraciones de variables (C).
fn recolectar_declaraciones_preorden(
    nodo: &AstNode,
    tabla_hash: &mut HashMap<String, SymbolRecord>,
    next_loc: &mut usize,
) {
    let name = &nodo.name;

    if name.contains("Programa Principal") || name.to_lowercase().contains("main") {
        tabla_hash.entry("main".to_string()).or_insert_with(|| SymbolRecord {
            tipo: "Punto de Entrada".to_string(),
            lineas: Vec::new(),
            location: None,
        });
    }

    if name.starts_with("Declaración Variable") {
        if let Some(children) = &nodo.children {
            let mut tipo_heredado = "Variable".to_string();
            for c in children {
                if c.name.starts_with("Tipo: ") {
                    tipo_heredado = c.name.replacen("Tipo: ", "", 1).trim().to_string();
                    break;
                }
            }

            for c in children {
                if c.name.starts_with("ID: ") {
                    let id = c.name.replacen("ID: ", "", 1).trim().to_string();
                    if !id.is_empty() && !tabla_hash.contains_key(&id) {
                        let loc = *next_loc;
                        *next_loc += 1;
                        tabla_hash.insert(id, SymbolRecord {
                            tipo: tipo_heredado.clone(),
                            lineas: Vec::new(),
                            location: Some(loc),
                        });
                    }
                }
            }
        }
    }

    if let Some(children) = &nodo.children {
        for child in children {
            recolectar_declaraciones_preorden(child, tabla_hash, next_loc);
        }
    }
}

pub fn generar_con_ast(codigo: &str, ast_root: Option<&AstNode>) -> SymbolsResult {
    generar_con_ast_lenguaje(codigo, ast_root, Lenguaje::C)
}

pub fn generar_con_ast_lenguaje(
    codigo: &str,
    ast_root: Option<&AstNode>,
    lang: Lenguaje,
) -> SymbolsResult {
    let lex_res = lexer::analizar_con_lenguaje(codigo, lang);
    let tokens = &lex_res.tokens;

    if lang == Lenguaje::Html {
        return generar_simbolos_html(tokens);
    }

    let mut tabla_hash: HashMap<String, SymbolRecord> = HashMap::new();
    let mut orden_insercion: Vec<String> = Vec::new();
    let mut next_loc: usize = 0;

    if lang == Lenguaje::Ruby {
        for (idx, tok) in tokens.iter().enumerate() {
            let after_dot = idx > 0 && tokens[idx - 1].lexema == ".";
            let is_sym_type = matches!(
                tok.tipo.as_str(),
                "ID" | "SIGIL_INSTANCIA" | "SIGIL_CLASE" | "SIGIL_GLOBAL" | "CONSTANTE" | "SIMBOLO_RUBY"
            );
            if !is_sym_type || (tok.tipo == "ID" && after_dot) {
                continue;
            }
            if !tabla_hash.contains_key(&tok.lexema) {
                let (tipo, loc) = match tok.tipo.as_str() {
                    "SIGIL_INSTANCIA" => {
                        let l = next_loc;
                        next_loc += 1;
                        ("Instancia (@ivar)".to_string(), Some(l))
                    }
                    "SIGIL_CLASE" => {
                        let l = next_loc;
                        next_loc += 1;
                        ("Clase (@@cvar)".to_string(), Some(l))
                    }
                    "SIGIL_GLOBAL" => {
                        let l = next_loc;
                        next_loc += 1;
                        ("Global ($gvar)".to_string(), Some(l))
                    }
                    "SIMBOLO_RUBY" => ("Símbolo (:sym, Tabla Global)".to_string(), None),
                    "CONSTANTE" => {
                        let is_cls = ast_root
                            .map(|ast| contiene_clase(ast, &tok.lexema))
                            .unwrap_or(false);
                        if is_cls {
                            ("Clase (Ruby)".to_string(), None)
                        } else {
                            let l = next_loc;
                            next_loc += 1;
                            ("Constante (Ruby)".to_string(), Some(l))
                        }
                    }
                    _ => {
                        let is_func = ast_root
                            .map(|ast| contiene_funcion(ast, &tok.lexema))
                            .unwrap_or(false);
                        if is_func {
                            ("Método (Ruby)".to_string(), None)
                        } else {
                            let l = next_loc;
                            next_loc += 1;
                            ("Local (Ruby)".to_string(), Some(l))
                        }
                    }
                };
                tabla_hash.insert(
                    tok.lexema.clone(),
                    SymbolRecord {
                        tipo,
                        lineas: vec![tok.linea],
                        location: loc,
                    },
                );
                orden_insercion.push(tok.lexema.clone());
            } else if let Some(rec) = tabla_hash.get_mut(&tok.lexema) {
                rec.lineas.push(tok.linea);
            }
        }
    } else if lang == Lenguaje::Tiny || lang == Lenguaje::Python {
        for tok in tokens {
            if tok.tipo == "ID" {
                let is_func = if let Some(ast) = ast_root {
                    contiene_funcion(ast, &tok.lexema)
                } else {
                    false
                };
                if !tabla_hash.contains_key(&tok.lexema) {
                    let (tipo, loc) = if is_func {
                        ("Función".to_string(), None)
                    } else {
                        let l = next_loc;
                        next_loc += 1;
                        (
                            if lang == Lenguaje::Tiny { "int (TINY)".to_string() } else { "var (Python)".to_string() },
                            Some(l),
                        )
                    };
                    tabla_hash.insert(
                        tok.lexema.clone(),
                        SymbolRecord {
                            tipo,
                            lineas: vec![tok.linea],
                            location: loc,
                        },
                    );
                    orden_insercion.push(tok.lexema.clone());
                } else if let Some(rec) = tabla_hash.get_mut(&tok.lexema) {
                    rec.lineas.push(tok.linea);
                }
            }
        }
    } else {
        if let Some(ast) = ast_root {
            recolectar_declaraciones_preorden(ast, &mut tabla_hash, &mut next_loc);
        }

        if tabla_hash.is_empty() {
            let mut idx = 0;
            while idx < tokens.len() {
                let tok = &tokens[idx];
                if tok.tipo == "RESERVADA" && ["int", "float", "bool", "real", "char"].contains(&tok.lexema.as_str()) {
                    let tipo = tok.lexema.clone();
                    idx += 1;
                    while idx < tokens.len() {
                        let next = &tokens[idx];
                        if next.tipo == "ID" {
                            if !tabla_hash.contains_key(&next.lexema) {
                                let loc = next_loc;
                                next_loc += 1;
                                tabla_hash.insert(next.lexema.clone(), SymbolRecord {
                                    tipo: tipo.clone(),
                                    lineas: Vec::new(),
                                    location: Some(loc),
                                });
                            }
                        } else if next.lexema == ";" {
                            break;
                        }
                        idx += 1;
                    }
                } else if tok.tipo == "RESERVADA" && tok.lexema == "main" {
                    tabla_hash.entry("main".to_string()).or_insert_with(|| SymbolRecord {
                        tipo: "Punto de Entrada".to_string(),
                        lineas: vec![tok.linea],
                        location: None,
                    });
                }
                idx += 1;
            }
        }

        for tok in tokens {
            if tok.tipo == "ID" {
                if let Some(rec) = tabla_hash.get_mut(&tok.lexema) {
                    rec.lineas.push(tok.linea);
                }
            } else if tok.tipo == "RESERVADA" && tok.lexema == "main" {
                if let Some(rec) = tabla_hash.get_mut("main") {
                    rec.lineas.push(tok.linea);
                }
            }
        }

        orden_insercion = tabla_hash.keys().cloned().collect();
        orden_insercion.sort();
    }

    let mut lista_salida = Vec::new();
    for id in orden_insercion {
        if let Some(mut record) = tabla_hash.remove(&id) {
            record.lineas.sort();
            let lineas_str = record
                .lineas
                .iter()
                .map(|l| l.to_string())
                .collect::<Vec<String>>()
                .join(", ");
            lista_salida.push(SymbolInfo {
                identificador: id,
                tipo: record.tipo,
                lineas: lineas_str,
                location: record.location,
            });
        }
    }

    SymbolsResult {
        success: true,
        simbolos: lista_salida,
    }
}

fn contiene_funcion(nodo: &AstNode, nombre: &str) -> bool {
    if nodo.name == format!("Función: {}", nombre) {
        return true;
    }
    if let Some(ch) = &nodo.children {
        for c in ch {
            if contiene_funcion(c, nombre) {
                return true;
            }
        }
    }
    false
}

fn contiene_clase(nodo: &AstNode, nombre: &str) -> bool {
    if nodo.name == format!("Clase: {}", nombre)
        || nodo.name.starts_with(&format!("Clase: {} <", nombre))
    {
        return true;
    }
    if let Some(ch) = &nodo.children {
        for c in ch {
            if contiene_clase(c, nombre) {
                return true;
            }
        }
    }
    false
}

fn generar_simbolos_html(tokens: &[lexer::Token]) -> SymbolsResult {
    let mut mapa: HashMap<String, (String, Vec<usize>)> = HashMap::new();
    let mut orden: Vec<String> = Vec::new();

    for tok in tokens {
        if tok.tipo == "TAG_OPEN" || tok.tipo == "TAG_SELF" {
            let tag = tok
                .lexema
                .trim_start_matches('<')
                .split(|c: char| c.is_whitespace() || c == '/' || c == '>')
                .next()
                .unwrap_or("tag")
                .to_lowercase();
            let key = format!("<{}>", tag);
            if !mapa.contains_key(&key) {
                mapa.insert(key.clone(), ("Etiqueta HTML".to_string(), vec![tok.linea]));
                orden.push(key);
            } else {
                mapa.get_mut(&key).unwrap().1.push(tok.linea);
            }
        }
    }

    let simbolos = orden
        .into_iter()
        .map(|k| {
            let (tipo, lineas) = mapa.remove(&k).unwrap();
            SymbolInfo {
                identificador: k,
                tipo,
                lineas: lineas.iter().map(|l| l.to_string()).collect::<Vec<_>>().join(", "),
                location: None,
            }
        })
        .collect();

    SymbolsResult {
        success: true,
        simbolos,
    }
}
