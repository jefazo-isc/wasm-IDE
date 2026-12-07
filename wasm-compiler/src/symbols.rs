use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use crate::parser::AstNode;
use crate::lexer;
use crate::lang::Lenguaje;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExprTipo {
    Int,
    Float,
    Bool,
    String,
}

impl ExprTipo {
    pub fn from_type_name(s: &str) -> Self {
        match s.trim().to_lowercase().as_str() {
            "float" | "real" | "double" | "decimal" => ExprTipo::Float,
            "bool" | "booleano" | "boolean" => ExprTipo::Bool,
            "string" | "str" | "cadena" => ExprTipo::String,
            _ => ExprTipo::Int,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            ExprTipo::Int => "int",
            ExprTipo::Float => "float",
            ExprTipo::Bool => "bool",
            ExprTipo::String => "string",
        }
    }
}

pub fn tamano_bytes_tipo(tipo: &str) -> usize {
    let low = tipo.trim().to_lowercase();
    if low.starts_with("double") {
        8
    } else if low.starts_with("float") || low.starts_with("real") || low.starts_with("decimal") {
        4
    } else if low.starts_with("bool") || low.starts_with("char") {
        1
    } else if low.starts_with("string") || low.starts_with("str") {
        8
    } else {
        4
    }
}

pub fn alinear_offset(offset: usize, align: usize) -> usize {
    if align <= 1 {
        return offset;
    }
    let rem = offset % align;
    if rem == 0 {
        offset
    } else {
        offset + (align - rem)
    }
}

pub fn inferir_tipo_expr(
    nodo: &AstNode,
    tipos: &HashMap<String, ExprTipo>,
    lang: Lenguaje,
) -> ExprTipo {
    let name = &nodo.name;
    if name.starts_with("Número: ") || name.starts_with("Numero: ") {
        let v = name
            .replacen("Número: ", "", 1)
            .replacen("Numero: ", "", 1);
        return if v.contains('.') {
            ExprTipo::Float
        } else {
            ExprTipo::Int
        };
    }
    if name.starts_with("Booleano:") {
        return ExprTipo::Bool;
    }
    if name.starts_with("Cadena:") {
        return ExprTipo::String;
    }
    if name.starts_with("Identificador: ") || name.starts_with("ID: ") {
        let id = name
            .replacen("Identificador: ", "", 1)
            .replacen("ID: ", "", 1)
            .trim()
            .to_string();
        return *tipos.get(&id).unwrap_or(&ExprTipo::Int);
    }
    if name.starts_with("Agrupación") {
        if let Some(ch) = &nodo.children {
            if let Some(f) = ch.first() {
                return inferir_tipo_expr(f, tipos, lang);
            }
        }
        return ExprTipo::Int;
    }
    if name.starts_with("Conversión (") {
        if name.contains("float") || name.contains("real") || name.contains("double") {
            return ExprTipo::Float;
        }
        return ExprTipo::Int;
    }
    if name == "Método (.to_f)" {
        return ExprTipo::Float;
    }
    if name == "Método (.to_i)" {
        return ExprTipo::Int;
    }
    if name.starts_with("Op Unaria") {
        if name.contains('!') {
            return ExprTipo::Bool;
        }
        if let Some(ch) = &nodo.children {
            if let Some(f) = ch.first() {
                return inferir_tipo_expr(f, tipos, lang);
            }
        }
        return ExprTipo::Int;
    }
    if name.starts_with("Operación Relacional") {
        if name.contains("<=>") {
            return ExprTipo::Int;
        }
        return ExprTipo::Bool;
    }
    if name.starts_with("Op Lógico") {
        return ExprTipo::Bool;
    }
    if name.starts_with("Operación Aditiva")
        || name.starts_with("Operación Multiplicativa")
        || name.starts_with("Potencia")
    {
        let mut t1 = ExprTipo::Int;
        let mut t2 = ExprTipo::Int;
        if let Some(ch) = &nodo.children {
            for c in ch {
                if c.name == "Izq" || c.name == "Base" {
                    if let Some(gc) = &c.children {
                        if let Some(s) = gc.first() {
                            t1 = inferir_tipo_expr(s, tipos, lang);
                        }
                    }
                } else if c.name == "Der" || c.name == "Exponente" {
                    if let Some(gc) = &c.children {
                        if let Some(s) = gc.first() {
                            t2 = inferir_tipo_expr(s, tipos, lang);
                        }
                    }
                }
            }
        }
        if name.contains('%') {
            return ExprTipo::Int;
        }
        if name.contains("//") {
            return if t1 == ExprTipo::Float || t2 == ExprTipo::Float {
                ExprTipo::Float
            } else {
                ExprTipo::Int
            };
        }
        if lang == Lenguaje::Python && name.contains('/') {
            return ExprTipo::Float;
        }
        if t1 == ExprTipo::Float || t2 == ExprTipo::Float {
            return ExprTipo::Float;
        }
        return ExprTipo::Int;
    }
    ExprTipo::Int
}

pub fn inferir_tipos_variables(ast: &AstNode, lang: Lenguaje) -> HashMap<String, ExprTipo> {
    let mut tipos: HashMap<String, ExprTipo> = HashMap::new();

    fn recolectar_c(nodo: &AstNode, tipos: &mut HashMap<String, ExprTipo>) {
        if nodo.name.starts_with("Declaración Variable") {
            if let Some(ch) = &nodo.children {
                let mut tp = ExprTipo::Int;
                for c in ch {
                    if c.name.starts_with("Tipo:") {
                        let ts = c.name.replacen("Tipo:", "", 1);
                        tp = ExprTipo::from_type_name(&ts);
                        break;
                    }
                }
                for c in ch {
                    if c.name.starts_with("ID:") {
                        let id = c.name.replacen("ID:", "", 1).trim().to_string();
                        if !id.is_empty() {
                            tipos.entry(id).or_insert(tp);
                        }
                    }
                }
            }
        }
        if let Some(ch) = &nodo.children {
            for c in ch {
                recolectar_c(c, tipos);
            }
        }
    }

    fn pasada_dinamica(
        nodo: &AstNode,
        tipos: &mut HashMap<String, ExprTipo>,
        lang: Lenguaje,
        changed: &mut bool,
    ) {
        let name = &nodo.name;
        if name == "Entrada (cin)" || name.starts_with("Sentencia IN") {
            if let Some(ch) = &nodo.children {
                for c in ch {
                    if c.name.starts_with("Destino (float):") {
                        let id = c.name.replacen("Destino (float):", "", 1).trim().to_string();
                        if tipos.get(&id) != Some(&ExprTipo::Float) {
                            tipos.insert(id, ExprTipo::Float);
                            *changed = true;
                        }
                    } else if c.name.starts_with("Destino:") || c.name.starts_with("ID:") {
                        let id = c
                            .name
                            .replacen("Destino:", "", 1)
                            .replacen("ID:", "", 1)
                            .trim()
                            .to_string();
                        if !id.is_empty() && !tipos.contains_key(&id) {
                            tipos.insert(id, ExprTipo::Int);
                            *changed = true;
                        }
                    }
                }
            }
            return;
        }
        if name.starts_with("Asignación:") {
            let id = name.replacen("Asignación:", "", 1).trim().to_string();
            if let Some(ch) = &nodo.children {
                if let Some(expr) = ch.first() {
                    let t = inferir_tipo_expr(expr, tipos, lang);
                    if !id.is_empty() {
                        let prev = tipos.get(&id).copied();
                        if t == ExprTipo::Float && prev != Some(ExprTipo::Float) {
                            tipos.insert(id, ExprTipo::Float);
                            *changed = true;
                        } else if prev.is_none() {
                            tipos.insert(id, t);
                            *changed = true;
                        }
                    }
                }
            }
            return;
        }
        if name.starts_with("Asignación") {
            let mut id = String::new();
            let mut expr_opt: Option<&AstNode> = None;
            if let Some(ch) = &nodo.children {
                for c in ch {
                    if c.name.starts_with("Variable:") {
                        id = c.name.replacen("Variable:", "", 1).trim().to_string();
                    } else if c.name == "Valor" {
                        if let Some(gc) = &c.children {
                            expr_opt = gc.first();
                        }
                    }
                }
            }
            if !id.is_empty() {
                if let Some(expr) = expr_opt {
                    let t = inferir_tipo_expr(expr, tipos, lang);
                    let prev = tipos.get(&id).copied();
                    if t == ExprTipo::Float && prev != Some(ExprTipo::Float) {
                        tipos.insert(id, ExprTipo::Float);
                        *changed = true;
                    } else if prev.is_none() {
                        tipos.insert(id, t);
                        *changed = true;
                    }
                }
            }
            return;
        }
        if let Some(ch) = &nodo.children {
            for c in ch {
                pasada_dinamica(c, tipos, lang, changed);
            }
        }
    }

    if lang == Lenguaje::C {
        recolectar_c(ast, &mut tipos);
    } else {
        for _ in 0..6 {
            let mut changed = false;
            pasada_dinamica(ast, &mut tipos, lang, &mut changed);
            if !changed {
                break;
            }
        }
    }
    tipos
}

pub fn recolectar_tipos_declarados(ast: &AstNode) -> HashMap<String, String> {
    let mut mapa = HashMap::new();
    fn walk(nodo: &AstNode, mapa: &mut HashMap<String, String>) {
        if nodo.name.starts_with("Declaración Variable") {
            if let Some(ch) = &nodo.children {
                let mut tipo_str = "int".to_string();
                for c in ch {
                    if c.name.starts_with("Tipo:") {
                        tipo_str = c.name.replacen("Tipo:", "", 1).trim().to_string();
                        break;
                    }
                }
                for c in ch {
                    if c.name.starts_with("ID:") {
                        let id = c.name.replacen("ID:", "", 1).trim().to_string();
                        if !id.is_empty() {
                            mapa.entry(id).or_insert_with(|| tipo_str.clone());
                        }
                    }
                }
            }
        }
        if let Some(ch) = &nodo.children {
            for c in ch {
                walk(c, mapa);
            }
        }
    }
    walk(ast, &mut mapa);
    mapa
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SymbolInfo {
    pub identificador: String,
    pub tipo: String,
    pub lineas: String,
    pub location: Option<usize>,
    pub tamano_bytes: Option<usize>,
    pub offset_bytes: Option<usize>,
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

    let tipos_inferidos: HashMap<String, ExprTipo> = ast_root
        .map(|ast| inferir_tipos_variables(ast, lang))
        .unwrap_or_default();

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
                            let suf = match tipos_inferidos.get(&tok.lexema) {
                                Some(ExprTipo::Float) => "Float (Ruby)",
                                Some(ExprTipo::Bool) => "Bool (Ruby)",
                                Some(ExprTipo::String) => "String (Ruby)",
                                _ => "Local (Ruby)",
                            };
                            (suf.to_string(), Some(l))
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
                            if lang == Lenguaje::Tiny {
                                match tipos_inferidos.get(&tok.lexema) {
                                    Some(ExprTipo::Float) => "float (TINY)".to_string(),
                                    _ => "int (TINY)".to_string(),
                                }
                            } else {
                                match tipos_inferidos.get(&tok.lexema) {
                                    Some(ExprTipo::Float) => "float (Python)".to_string(),
                                    Some(ExprTipo::Bool) => "bool (Python)".to_string(),
                                    Some(ExprTipo::String) => "str (Python)".to_string(),
                                    _ => "int (Python)".to_string(),
                                }
                            },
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
                if tok.tipo == "RESERVADA" && ["int", "float", "double", "bool", "real", "char"].contains(&tok.lexema.as_str()) {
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
                        } else if next.lexema == "=" {
                            idx += 1;
                            while idx < tokens.len()
                                && tokens[idx].lexema != ","
                                && tokens[idx].lexema != ";"
                            {
                                idx += 1;
                            }
                            if idx < tokens.len() && tokens[idx].lexema == ";" {
                                break;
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

    // Calcular tamaños y desplazamientos en bytes respetando el orden real de `location` (Unidad III)
    let mut por_loc: Vec<(usize, String, String)> = tabla_hash
        .iter()
        .filter_map(|(id, rec)| rec.location.map(|loc| (loc, id.clone(), rec.tipo.clone())))
        .collect();
    por_loc.sort_by_key(|(loc, _, _)| *loc);

    let mut offsets_por_id: HashMap<String, (usize, usize)> = HashMap::new();
    let mut byte_cursor: usize = 0;
    for (_, id, tipo_str) in por_loc {
        let sz = tamano_bytes_tipo(&tipo_str);
        let align = if sz >= 4 { 4 } else { 1 };
        let aligned = alinear_offset(byte_cursor, align);
        byte_cursor = aligned + sz;
        offsets_por_id.insert(id, (sz, aligned));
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
            let (tamano_bytes, offset_bytes) = if let Some(&(sz, off)) = offsets_por_id.get(&id) {
                (Some(sz), Some(off))
            } else {
                (None, None)
            };
            lista_salida.push(SymbolInfo {
                identificador: id,
                tipo: record.tipo,
                lineas: lineas_str,
                location: record.location,
                tamano_bytes,
                offset_bytes,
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
                tamano_bytes: None,
                offset_bytes: None,
            }
        })
        .collect();

    SymbolsResult {
        success: true,
        simbolos,
    }
}
