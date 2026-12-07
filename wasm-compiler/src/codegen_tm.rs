use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use crate::parser::{self, AstNode};
use crate::lexer;
use crate::lang::Lenguaje;
use crate::symbols::{ExprTipo, inferir_tipos_variables, recolectar_tipos_declarados, tamano_bytes_tipo};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MemVar {
    pub variable: String,
    pub location: usize,
    pub tipo: String,
    pub tamano_bytes: usize,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TmCodeResult {
    pub success: bool,
    pub codigo_tm: String,
    pub mapa_memoria: Vec<MemVar>,
    pub total_instrucciones: usize,
}

fn extraer_op_tm(name: &str) -> &'static str {
    if name.starts_with("Potencia") {
        return "^";
    }
    if name.starts_with("Operación Aditiva") {
        return if name.contains('+') { "+" } else { "-" };
    }
    if name.starts_with("Operación Multiplicativa") {
        if name.contains("//") { return "//"; }
        if name.contains('*') { return "*"; }
        if name.contains('/') { return "/"; }
        if name.contains('%') { return "%"; }
    }
    if name.starts_with("Operación Relacional") {
        if name.contains("<=>") { return "<=>"; }
        if name.contains("===") { return "==="; }
        if name.contains("<=") { return "<="; }
        if name.contains(">=") { return ">="; }
        if name.contains("==") { return "=="; }
        if name.contains("!=") { return "!="; }
        if name.contains('<') { return "<"; }
        if name.contains('>') { return ">"; }
    }
    if name.starts_with("Op Lógico") {
        if name.contains("&&") { return "&&"; }
        if name.contains("||") { return "||"; }
    }
    ""
}

fn formatear_float_tm(val: f64) -> String {
    if !val.is_finite() {
        "0.0".to_string()
    } else if val.fract() == 0.0 && val.abs() < 9e15 {
        format!("{}.0", val as i64)
    } else {
        format!("{}", val)
    }
}

fn decodificar_escapes_cadena(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('r') => out.push('\r'),
                Some('"') => out.push('"'),
                Some('\'') => out.push('\''),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(ch);
        }
    }
    out
}

fn codificar_escapes_str_tm(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            _ => out.push(ch),
        }
    }
    out
}

struct TmGen {
    emit_loc: usize,
    high_emit_loc: usize,
    tmp_offset: isize,
    lines: Vec<String>,
    vars: HashMap<String, (usize, ExprTipo)>,
    inferred_types: HashMap<String, ExprTipo>,
    declared_types: HashMap<String, String>,
    next_var_loc: usize,
    strings: Vec<String>,
    uses_float: bool,
    lang: Lenguaje,
}

impl TmGen {
    fn new(
        inferred_types: HashMap<String, ExprTipo>,
        declared_types: HashMap<String, String>,
        lang: Lenguaje,
    ) -> Self {
        Self {
            emit_loc: 0,
            high_emit_loc: 0,
            tmp_offset: 0,
            lines: Vec::new(),
            vars: HashMap::new(),
            inferred_types,
            declared_types,
            next_var_loc: 0,
            strings: Vec::new(),
            uses_float: false,
            lang,
        }
    }

    fn get_var(&mut self, name: &str) -> (usize, ExprTipo) {
        if let Some(&entry) = self.vars.get(name) {
            entry
        } else {
            let l = self.next_var_loc;
            self.next_var_loc += 1;
            let tp = *self.inferred_types.get(name).unwrap_or(&ExprTipo::Int);
            self.vars.insert(name.to_string(), (l, tp));
            (l, tp)
        }
    }

    fn register_var_with_type(&mut self, name: &str, tp: ExprTipo) -> usize {
        if let Some(&(loc, _)) = self.vars.get(name) {
            loc
        } else {
            let l = self.next_var_loc;
            self.next_var_loc += 1;
            self.vars.insert(name.to_string(), (l, tp));
            l
        }
    }

    fn add_string(&mut self, raw: &str) -> usize {
        let trimmed = raw.trim();
        let inner = if (trimmed.starts_with('"') && trimmed.ends_with('"') && trimmed.len() >= 2)
            || (trimmed.starts_with('\'') && trimmed.ends_with('\'') && trimmed.len() >= 2)
        {
            &trimmed[1..trimmed.len() - 1]
        } else {
            trimmed
        };
        let decoded = decodificar_escapes_cadena(inner);
        if let Some(pos) = self.strings.iter().position(|s| s == &decoded) {
            pos
        } else {
            let idx = self.strings.len();
            self.strings.push(decoded);
            idx
        }
    }

    fn emit_line(&mut self, loc: usize, text: String) {
        while self.lines.len() <= loc {
            self.lines.push(String::new());
        }
        self.lines[loc] = text;
    }

    fn emit_ro(&mut self, op: &str, r: usize, s: usize, t: usize, c: &str) {
        let loc = self.emit_loc;
        self.emit_loc += 1;
        if self.high_emit_loc < self.emit_loc {
            self.high_emit_loc = self.emit_loc;
        }
        let line = format!("{:3}:  {:5}  {},{},{} \t* {}", loc, op, r, s, t, c);
        self.emit_line(loc, line);
    }

    fn emit_rm(&mut self, op: &str, r: usize, d: isize, s: usize, c: &str) {
        let loc = self.emit_loc;
        self.emit_loc += 1;
        if self.high_emit_loc < self.emit_loc {
            self.high_emit_loc = self.emit_loc;
        }
        let line = format!("{:3}:  {:5}  {},{}({}) \t* {}", loc, op, r, d, s, c);
        self.emit_line(loc, line);
    }

    fn emit_rm_float(&mut self, op: &str, r: usize, d: f64, s: usize, c: &str) {
        self.uses_float = true;
        let loc = self.emit_loc;
        self.emit_loc += 1;
        if self.high_emit_loc < self.emit_loc {
            self.high_emit_loc = self.emit_loc;
        }
        let val_str = formatear_float_tm(d);
        let line = format!("{:3}:  {:5}  {},{}({}) \t* {}", loc, op, r, val_str, s, c);
        self.emit_line(loc, line);
    }

    fn emit_skip(&mut self, how_many: usize) -> usize {
        let i = self.emit_loc;
        self.emit_loc += how_many;
        if self.high_emit_loc < self.emit_loc {
            self.high_emit_loc = self.emit_loc;
        }
        i
    }

    fn emit_backup(&mut self, loc: usize) {
        self.emit_loc = loc;
    }

    fn emit_restore(&mut self) {
        self.emit_loc = self.high_emit_loc;
    }

    fn emit_rm_abs(&mut self, op: &str, r: usize, a: usize, c: &str) {
        let loc = self.emit_loc;
        self.emit_loc += 1;
        let offset = (a as isize) - (loc as isize) - 1;
        if self.high_emit_loc < self.emit_loc {
            self.high_emit_loc = self.emit_loc;
        }
        let line = format!("{:3}:  {:5}  {},{}({}) \t* {}", loc, op, r, offset, 7, c);
        self.emit_line(loc, line);
    }

    fn gen_expr(&mut self, nodo: &AstNode) -> ExprTipo {
        let name = &nodo.name;
        if name.starts_with("Número: ") {
            let val_str = name.replacen("Número: ", "", 1).trim().to_string();
            if val_str.contains('.') {
                let fval = val_str.parse::<f64>().unwrap_or(0.0);
                self.emit_rm_float("LDCF", 0, fval, 0, "cargar constante float");
                return ExprTipo::Float;
            }
            let val = val_str.parse::<isize>().unwrap_or(0);
            self.emit_rm("LDC", 0, val, 0, "cargar constante");
            return ExprTipo::Int;
        }
        if name.starts_with("Booleano: ") {
            let val = if name.contains("true") { 1 } else { 0 };
            self.emit_rm("LDC", 0, val, 0, "cargar booleano");
            return ExprTipo::Bool;
        }
        if name.starts_with("Identificador: ") {
            let id = name.replacen("Identificador: ", "", 1).trim().to_string();
            let (loc, tp) = self.get_var(&id);
            self.emit_rm("LD", 0, loc as isize, 5, &format!("cargar id {} ({})", id, tp.as_str()));
            return tp;
        }
        if name.starts_with("Conversión (") {
            let target = if name.contains("int") { ExprTipo::Int } else { ExprTipo::Float };
            if let Some(ch) = &nodo.children {
                if let Some(f) = ch.first() {
                    let src_t = self.gen_expr(f);
                    if target == ExprTipo::Float && src_t != ExprTipo::Float {
                        self.uses_float = true;
                        self.emit_ro("ITOF", 0, 0, 0, "conversión explícita int -> float");
                    } else if target == ExprTipo::Int && src_t == ExprTipo::Float {
                        self.uses_float = true;
                        self.emit_ro("FTOI", 0, 0, 0, "conversión explícita float -> int");
                    }
                }
            }
            return target;
        }
        if name == "Método (.to_f)" || name == "Método (.to_i)" {
            let target = if name == "Método (.to_f)" { ExprTipo::Float } else { ExprTipo::Int };
            if let Some(ch) = &nodo.children {
                if let Some(f) = ch.first() {
                    let src_t = self.gen_expr(f);
                    if target == ExprTipo::Float && src_t != ExprTipo::Float {
                        self.uses_float = true;
                        self.emit_ro("ITOF", 0, 0, 0, "Ruby .to_f (int -> float)");
                    } else if target == ExprTipo::Int && src_t == ExprTipo::Float {
                        self.uses_float = true;
                        self.emit_ro("FTOI", 0, 0, 0, "Ruby .to_i (float -> int)");
                    }
                }
            }
            return target;
        }
        if name.starts_with("Agrupación") {
            if let Some(ch) = &nodo.children {
                if let Some(f) = ch.first() {
                    return self.gen_expr(f);
                }
            }
            return ExprTipo::Int;
        }
        if name.starts_with("Op Unaria") {
            if let Some(ch) = &nodo.children {
                if let Some(f) = ch.first() {
                    let t = self.gen_expr(f);
                    if name.contains('+') && !name.contains("++") {
                        return t;
                    } else if name.contains("++") {
                        if t == ExprTipo::Float {
                            self.emit_rm_float("LDCF", 1, 1.0, 0, "const 1.0");
                            self.emit_ro("FADD", 0, 0, 1, "inc float");
                        } else {
                            self.emit_rm("LDC", 1, 1, 0, "const 1");
                            self.emit_ro("ADD", 0, 0, 1, "inc int");
                        }
                        return t;
                    } else if name.contains("--") {
                        if t == ExprTipo::Float {
                            self.emit_rm_float("LDCF", 1, 1.0, 0, "const 1.0");
                            self.emit_ro("FSUB", 0, 0, 1, "dec float");
                        } else {
                            self.emit_rm("LDC", 1, 1, 0, "const 1");
                            self.emit_ro("SUB", 0, 0, 1, "dec int");
                        }
                        return t;
                    } else if name.contains('-') {
                        if t == ExprTipo::Float {
                            self.emit_rm_float("LDCF", 1, 0.0, 0, "0.0 para negación float");
                            self.emit_ro("FSUB", 0, 1, 0, "negativo unario float");
                        } else {
                            self.emit_rm("LDC", 1, 0, 0, "0 para negación");
                            self.emit_ro("SUB", 0, 1, 0, "negativo unario");
                        }
                        return t;
                    } else if name.contains('!') {
                        self.emit_rm("JEQ", 0, 2, 7, "si 0 -> 1");
                        self.emit_rm("LDC", 0, 0, 0, "falso");
                        self.emit_rm("LDA", 7, 1, 7, "saltar");
                        self.emit_rm("LDC", 0, 1, 0, "verdadero");
                        return ExprTipo::Bool;
                    }
                }
            }
            return ExprTipo::Int;
        }

        // Operación binaria
        let mut izq: Option<&AstNode> = None;
        let mut der: Option<&AstNode> = None;
        if let Some(ch) = &nodo.children {
            for c in ch {
                if c.name == "Izq" || c.name == "Base" {
                    if let Some(gc) = &c.children {
                        izq = gc.first();
                    }
                } else if c.name == "Der" || c.name == "Exponente" {
                    if let Some(gc) = &c.children {
                        der = gc.first();
                    }
                }
            }
        }

        let op = extraer_op_tm(name);
        if let (Some(l), Some(r)) = (izq, der) {
            // Evaluación con corto circuito real para && y || (Unidad II §7.2 - evita divisiones por cero indebidas)
            if op == "&&" {
                let _ = self.gen_expr(l);
                let j_false1 = self.emit_skip(1);
                let _ = self.gen_expr(r);
                let j_false2 = self.emit_skip(1);
                self.emit_rm("LDC", 0, 1, 0, "&& verdadero");
                let j_end = self.emit_skip(1);
                let false_loc = self.emit_skip(0);
                self.emit_rm("LDC", 0, 0, 0, "&& falso");
                let end_loc = self.emit_skip(0);
                self.emit_backup(j_false1);
                self.emit_rm_abs("JEQ", 0, false_loc, "&& corto circuito izq");
                self.emit_backup(j_false2);
                self.emit_rm_abs("JEQ", 0, false_loc, "&& corto circuito der");
                self.emit_backup(j_end);
                self.emit_rm_abs("LDA", 7, end_loc, "&& fin");
                self.emit_restore();
                return ExprTipo::Bool;
            }
            if op == "||" {
                let _ = self.gen_expr(l);
                let j_true1 = self.emit_skip(1);
                let _ = self.gen_expr(r);
                let j_true2 = self.emit_skip(1);
                self.emit_rm("LDC", 0, 0, 0, "|| falso");
                let j_end = self.emit_skip(1);
                let true_loc = self.emit_skip(0);
                self.emit_rm("LDC", 0, 1, 0, "|| verdadero");
                let end_loc = self.emit_skip(0);
                self.emit_backup(j_true1);
                self.emit_rm_abs("JNE", 0, true_loc, "|| corto circuito izq");
                self.emit_backup(j_true2);
                self.emit_rm_abs("JNE", 0, true_loc, "|| corto circuito der");
                self.emit_backup(j_end);
                self.emit_rm_abs("LDA", 7, end_loc, "|| fin");
                self.emit_restore();
                return ExprTipo::Bool;
            }

            let t_izq = self.gen_expr(l);
            let tmp = self.tmp_offset;
            self.tmp_offset -= 1;
            self.emit_rm("ST", 0, tmp, 6, "op: guardar izq");
            let t_der = self.gen_expr(r);
            self.tmp_offset += 1;
            self.emit_rm("LD", 1, tmp, 6, "op: cargar izq");

            let es_rel = matches!(op, "<" | ">" | "<=" | ">=" | "==" | "===" | "!=" | "<=>");
            let es_log = matches!(op, "&&" | "||");
            let es_float = !es_log
                && op != "%"
                && op != "//"
                && (t_izq == ExprTipo::Float
                    || t_der == ExprTipo::Float
                    || (self.lang == Lenguaje::Python && op == "/"));

            if es_float {
                self.uses_float = true;
                if t_izq != ExprTipo::Float {
                    self.emit_ro("ITOF", 1, 1, 0, "coerción int -> float (izq)");
                }
                if t_der != ExprTipo::Float {
                    self.emit_ro("ITOF", 0, 0, 0, "coerción int -> float (der)");
                }
            }

            let sub_op = if es_float { "FSUB" } else { "SUB" };

            match op {
                "+" => {
                    if es_float {
                        self.emit_ro("FADD", 0, 1, 0, "op + (float)");
                        return ExprTipo::Float;
                    } else {
                        self.emit_ro("ADD", 0, 1, 0, "op +");
                        return ExprTipo::Int;
                    }
                }
                "-" => {
                    if es_float {
                        self.emit_ro("FSUB", 0, 1, 0, "op - (float)");
                        return ExprTipo::Float;
                    } else {
                        self.emit_ro("SUB", 0, 1, 0, "op -");
                        return ExprTipo::Int;
                    }
                }
                "*" => {
                    if es_float {
                        self.emit_ro("FMUL", 0, 1, 0, "op * (float)");
                        return ExprTipo::Float;
                    } else {
                        self.emit_ro("MUL", 0, 1, 0, "op *");
                        return ExprTipo::Int;
                    }
                }
                "/" => {
                    if es_float {
                        self.emit_ro("FDIV", 0, 1, 0, "op / (float)");
                        return ExprTipo::Float;
                    } else {
                        self.emit_ro("DIV", 0, 1, 0, "op / (div entera)");
                        return ExprTipo::Int;
                    }
                }
                "//" => {
                    if t_izq == ExprTipo::Float || t_der == ExprTipo::Float {
                        self.uses_float = true;
                        if t_izq != ExprTipo::Float {
                            self.emit_ro("ITOF", 1, 1, 0, "coerción int -> float (izq //)");
                        }
                        if t_der != ExprTipo::Float {
                            self.emit_ro("ITOF", 0, 0, 0, "coerción int -> float (der //)");
                        }
                        self.emit_ro("FDIV", 0, 1, 0, "op // (div float)");
                        self.emit_ro("FTOI", 0, 0, 0, "op // (truncar)");
                        self.emit_ro("ITOF", 0, 0, 0, "op // (resultado float)");
                        return ExprTipo::Float;
                    }
                    self.emit_ro("DIV", 0, 1, 0, "op // (div entera)");
                    return ExprTipo::Int;
                }
                "%" => {
                    self.emit_ro("DIV", 2, 1, 0, "mod: cociente");
                    self.emit_ro("MUL", 2, 2, 0, "mod: producto");
                    self.emit_ro("SUB", 0, 1, 2, "mod: residuo");
                    return ExprTipo::Int;
                }
                "^" => {
                    if es_float {
                        self.emit_ro("FPOW", 0, 1, 0, "op ^ (potencia float)");
                        return ExprTipo::Float;
                    } else {
                        self.emit_rm("LDA", 2, 0, 0, "exp en R2");
                        self.emit_rm("LDC", 0, 1, 0, "res = 1");
                        let loop_start = self.emit_skip(0);
                        let j_out = self.emit_skip(1);
                        self.emit_ro("MUL", 0, 0, 1, "res *= base");
                        self.emit_rm("LDC", 3, 1, 0, "const 1");
                        self.emit_ro("SUB", 2, 2, 3, "exp -= 1");
                        self.emit_rm_abs("LDA", 7, loop_start, "pow: repetir");
                        let loop_end = self.emit_skip(0);
                        self.emit_backup(j_out);
                        self.emit_rm_abs("JLE", 2, loop_end, "pow: salir si exp <= 0");
                        self.emit_restore();
                        return ExprTipo::Int;
                    }
                }
                "<=>" => {
                    self.emit_ro(sub_op, 0, 1, 0, "op <=>");
                    self.emit_rm("JLT", 0, 3, 7, "si < 0 -> -1");
                    self.emit_rm("JEQ", 0, 4, 7, "si == 0 -> 0");
                    self.emit_rm("LDC", 0, 1, 0, "mayor: 1");
                    self.emit_rm("LDA", 7, 3, 7, "fin <=>");
                    self.emit_rm("LDC", 0, -1, 0, "menor: -1");
                    self.emit_rm("LDA", 7, 1, 7, "fin <=>");
                    self.emit_rm("LDC", 0, 0, 0, "igual: 0");
                    return ExprTipo::Int;
                }
                "<=" => {
                    self.emit_ro(sub_op, 0, 1, 0, "op <=");
                    self.emit_rm("JLE", 0, 2, 7, "br si <=");
                    self.emit_rm("LDC", 0, 0, 0, "falso");
                    self.emit_rm("LDA", 7, 1, 7, "saltar");
                    self.emit_rm("LDC", 0, 1, 0, "verdadero");
                    return ExprTipo::Bool;
                }
                ">=" => {
                    self.emit_ro(sub_op, 0, 1, 0, "op >=");
                    self.emit_rm("JGE", 0, 2, 7, "br si >=");
                    self.emit_rm("LDC", 0, 0, 0, "falso");
                    self.emit_rm("LDA", 7, 1, 7, "saltar");
                    self.emit_rm("LDC", 0, 1, 0, "verdadero");
                    return ExprTipo::Bool;
                }
                "==" | "===" => {
                    self.emit_ro(sub_op, 0, 1, 0, "op ==");
                    self.emit_rm("JEQ", 0, 2, 7, "br si ==");
                    self.emit_rm("LDC", 0, 0, 0, "falso");
                    self.emit_rm("LDA", 7, 1, 7, "saltar");
                    self.emit_rm("LDC", 0, 1, 0, "verdadero");
                    return ExprTipo::Bool;
                }
                "!=" => {
                    self.emit_ro(sub_op, 0, 1, 0, "op !=");
                    self.emit_rm("JNE", 0, 2, 7, "br si !=");
                    self.emit_rm("LDC", 0, 0, 0, "falso");
                    self.emit_rm("LDA", 7, 1, 7, "saltar");
                    self.emit_rm("LDC", 0, 1, 0, "verdadero");
                    return ExprTipo::Bool;
                }
                "<" => {
                    self.emit_ro(sub_op, 0, 1, 0, "op <");
                    self.emit_rm("JLT", 0, 2, 7, "br si <");
                    self.emit_rm("LDC", 0, 0, 0, "falso");
                    self.emit_rm("LDA", 7, 1, 7, "saltar");
                    self.emit_rm("LDC", 0, 1, 0, "verdadero");
                    return ExprTipo::Bool;
                }
                ">" => {
                    self.emit_ro(sub_op, 0, 1, 0, "op >");
                    self.emit_rm("JGT", 0, 2, 7, "br si >");
                    self.emit_rm("LDC", 0, 0, 0, "falso");
                    self.emit_rm("LDA", 7, 1, 7, "saltar");
                    self.emit_rm("LDC", 0, 1, 0, "verdadero");
                    return ExprTipo::Bool;
                }
                "&&" => {
                    self.emit_ro("MUL", 0, 1, 0, "op &&");
                    return ExprTipo::Bool;
                }
                "||" => {
                    self.emit_ro("ADD", 0, 1, 0, "op ||");
                    self.emit_rm("JNE", 0, 2, 7, "br si != 0");
                    self.emit_rm("LDC", 0, 0, 0, "falso");
                    self.emit_rm("LDA", 7, 1, 7, "saltar");
                    self.emit_rm("LDC", 0, 1, 0, "verdadero");
                    return ExprTipo::Bool;
                }
                _ => {
                    if es_rel {
                        return ExprTipo::Bool;
                    }
                }
            }
        }
        ExprTipo::Int
    }

    fn gen_stmt(&mut self, nodo: &AstNode) {
        let name = &nodo.name;

        if name.starts_with("Declaración Variable") {
            if let Some(ch) = &nodo.children {
                let mut decl_tp = ExprTipo::Int;
                for c in ch {
                    if c.name.starts_with("Tipo:") {
                        let ts = c.name.replacen("Tipo:", "", 1);
                        decl_tp = ExprTipo::from_type_name(&ts);
                        if decl_tp == ExprTipo::Float {
                            self.uses_float = true;
                        }
                        break;
                    }
                }
                for c in ch {
                    if c.name.starts_with("ID:") {
                        let id = c.name.replacen("ID:", "", 1).trim().to_string();
                        if !id.is_empty() {
                            self.register_var_with_type(&id, decl_tp);
                        }
                    }
                }
            }
            return;
        }

        if name.starts_with("Función: ")
            || name.starts_with("Clase: ")
            || name.starts_with("Directiva ")
            || name.starts_with("Visibilidad: ")
        {
            return;
        }

        if name.starts_with("Asignación:") {
            let id = name.replacen("Asignación:", "", 1).trim().to_string();
            let (loc, dest_tp) = self.get_var(&id);
            let mut rhs_tp = ExprTipo::Int;
            if let Some(ch) = &nodo.children {
                if let Some(e) = ch.first() {
                    rhs_tp = self.gen_expr(e);
                }
            }
            if dest_tp == ExprTipo::Float && rhs_tp != ExprTipo::Float {
                self.uses_float = true;
                self.emit_ro("ITOF", 0, 0, 0, &format!("coerción int -> float para {}", id));
            } else if dest_tp == ExprTipo::Int && rhs_tp == ExprTipo::Float {
                self.uses_float = true;
                self.emit_ro("FTOI", 0, 0, 0, &format!("truncar float -> int para {}", id));
            }
            self.emit_rm("ST", 0, loc as isize, 5, &format!("asignar a {}", id));
            return;
        }

        if name.starts_with("Asignación") {
            let mut id = String::new();
            let mut expr_node: Option<&AstNode> = None;
            if let Some(ch) = &nodo.children {
                for c in ch {
                    if c.name.starts_with("Variable: ") {
                        id = c.name.replacen("Variable: ", "", 1).trim().to_string();
                    } else if c.name == "Valor" {
                        if let Some(gc) = &c.children {
                            expr_node = gc.first();
                        }
                    }
                }
            }
            if !id.is_empty() {
                let (loc, dest_tp) = self.get_var(&id);
                let mut rhs_tp = ExprTipo::Int;
                if let Some(e) = expr_node {
                    rhs_tp = self.gen_expr(e);
                }
                if dest_tp == ExprTipo::Float && rhs_tp != ExprTipo::Float {
                    self.uses_float = true;
                    self.emit_ro("ITOF", 0, 0, 0, &format!("coerción int -> float para {}", id));
                } else if dest_tp == ExprTipo::Int && rhs_tp == ExprTipo::Float {
                    self.uses_float = true;
                    self.emit_ro("FTOI", 0, 0, 0, &format!("truncar float -> int para {}", id));
                }
                self.emit_rm("ST", 0, loc as isize, 5, &format!("asignar a {}", id));
            }
            return;
        }

        if name.starts_with("Incremento") || name.starts_with("Decremento") {
            let is_inc = name.contains("++") || name.starts_with("Incremento");
            if let Some(ch) = &nodo.children {
                for c in ch {
                    if c.name.starts_with("Variable: ") {
                        let id = c.name.replacen("Variable: ", "", 1).trim().to_string();
                        let (loc, tp) = self.get_var(&id);
                        self.emit_rm("LD", 0, loc as isize, 5, &format!("cargar {}", id));
                        if tp == ExprTipo::Float {
                            self.emit_rm_float("LDCF", 1, 1.0, 0, "const 1.0");
                            self.emit_ro(if is_inc { "FADD" } else { "FSUB" }, 0, 0, 1, "inc/dec float");
                        } else {
                            self.emit_rm("LDC", 1, 1, 0, "const 1");
                            self.emit_ro(if is_inc { "ADD" } else { "SUB" }, 0, 0, 1, "inc/dec");
                        }
                        self.emit_rm("ST", 0, loc as isize, 5, &format!("guardar {}", id));
                    }
                }
            }
            return;
        }

        if name == "Entrada (cin)" || name.starts_with("Sentencia IN") {
            if let Some(ch) = &nodo.children {
                for c in ch {
                    let es_dest_float = c.name.starts_with("Destino (float):");
                    if es_dest_float || c.name.starts_with("Destino:") || c.name.starts_with("ID: ") {
                        let id = if es_dest_float {
                            c.name.replacen("Destino (float):", "", 1).trim().to_string()
                        } else if c.name.starts_with("Destino:") {
                            c.name.replacen("Destino:", "", 1).trim().to_string()
                        } else {
                            c.name.replacen("ID: ", "", 1).trim().to_string()
                        };
                        let (loc, tp) = self.get_var(&id);
                        if es_dest_float || tp == ExprTipo::Float {
                            self.uses_float = true;
                            self.emit_ro("INF", 0, 0, 0, &format!("leer float -> {}", id));
                        } else {
                            self.emit_ro("IN", 0, 0, 0, &format!("leer entero -> {}", id));
                        }
                        self.emit_rm("ST", 0, loc as isize, 5, &format!("guardar {}", id));
                    }
                }
            }
            return;
        }

        if name == "Salida (cout)" {
            if let Some(ch) = &nodo.children {
                for e in ch {
                    if e.name.starts_with("Cadena:") {
                        let raw_str = e.name.replacen("Cadena:", "", 1);
                        let s_idx = self.add_string(&raw_str);
                        self.emit_ro("OUTS", 0, s_idx, 0, &format!("escribir cadena {}", raw_str.trim()));
                    } else {
                        let tp = self.gen_expr(e);
                        if tp == ExprTipo::Float {
                            self.uses_float = true;
                            self.emit_ro("OUTF", 0, 0, 0, "escribir float");
                        } else {
                            self.emit_ro("OUT", 0, 0, 0, "escribir entero");
                        }
                    }
                }
            }
            return;
        }

        if name == "Sentencia IF" {
            let mut cond_node: Option<&AstNode> = None;
            let mut then_nodes: Vec<&AstNode> = Vec::new();
            let mut else_nodes: Vec<&AstNode> = Vec::new();

            if let Some(ch) = &nodo.children {
                for c in ch {
                    if c.name == "Condición" {
                        if let Some(gc) = &c.children { cond_node = gc.first(); }
                    } else if c.name == "Bloque THEN" {
                        if let Some(gc) = &c.children { then_nodes.extend(gc.iter()); }
                    } else if c.name == "Bloque ELSE" {
                        if let Some(gc) = &c.children { else_nodes.extend(gc.iter()); }
                    }
                }
            }

            if let Some(c) = cond_node {
                let _ = self.gen_expr(c);
            }
            let saved_loc1 = self.emit_skip(1);
            for s in then_nodes {
                self.gen_stmt(s);
            }
            let saved_loc2 = self.emit_skip(1);
            let current_loc = self.emit_skip(0);
            self.emit_backup(saved_loc1);
            self.emit_rm_abs("JEQ", 0, current_loc, "if: saltar a else");
            self.emit_restore();

            for s in else_nodes {
                self.gen_stmt(s);
            }
            let current_loc2 = self.emit_skip(0);
            self.emit_backup(saved_loc2);
            self.emit_rm_abs("LDA", 7, current_loc2, "if: saltar al final");
            self.emit_restore();
            return;
        }

        if name == "Bucle WHILE" {
            let start_loc = self.emit_skip(0);
            let mut cond_node: Option<&AstNode> = None;
            let mut body_nodes: Vec<&AstNode> = Vec::new();
            if let Some(ch) = &nodo.children {
                for c in ch {
                    if c.name == "Condición" {
                        if let Some(gc) = &c.children { cond_node = gc.first(); }
                    } else if c.name == "Cuerpo" {
                        if let Some(gc) = &c.children { body_nodes.extend(gc.iter()); }
                    }
                }
            }
            if let Some(c) = cond_node {
                let _ = self.gen_expr(c);
            }
            let jump_out = self.emit_skip(1);
            for s in body_nodes {
                self.gen_stmt(s);
            }
            self.emit_rm_abs("LDA", 7, start_loc, "while: volver al inicio");
            let end_loc = self.emit_skip(0);
            self.emit_backup(jump_out);
            self.emit_rm_abs("JEQ", 0, end_loc, "while: salir si falso");
            self.emit_restore();
            return;
        }

        if name.starts_with("Bucle DO-") {
            let es_until = name.contains("UNTIL");
            let start_loc = self.emit_skip(0);
            let mut cond_node: Option<&AstNode> = None;
            let mut body_nodes: Vec<&AstNode> = Vec::new();
            if let Some(ch) = &nodo.children {
                for c in ch {
                    if c.name == "Cuerpo" {
                        if let Some(gc) = &c.children { body_nodes.extend(gc.iter()); }
                    } else if c.name == "Condición" {
                        if let Some(gc) = &c.children { cond_node = gc.first(); }
                    }
                }
            }
            for s in body_nodes {
                self.gen_stmt(s);
            }
            if let Some(c) = cond_node {
                let _ = self.gen_expr(c);
            }
            if es_until {
                self.emit_rm_abs("JEQ", 0, start_loc, "repeat: volver si falso");
            } else {
                self.emit_rm_abs("JNE", 0, start_loc, "do-while: volver si verdadero");
            }
            return;
        }

        if let Some(ch) = &nodo.children {
            for c in ch {
                self.gen_stmt(c);
            }
        }
    }
}

pub fn generar_tm(codigo: &str, lang: Lenguaje) -> TmCodeResult {
    if lang == Lenguaje::Html {
        return TmCodeResult {
            success: false,
            codigo_tm: String::from("* HTML no genera código máquina TM.\n"),
            mapa_memoria: vec![],
            total_instrucciones: 0,
        };
    }

    let lex_res = lexer::analizar_con_lenguaje(codigo, lang);
    let mut p = parser::Parser::new(lex_res.tokens);
    let parse_res = p.parse_con_lenguaje(lang);

    let Some(ast) = parse_res.tree.as_ref() else {
        return TmCodeResult {
            success: false,
            codigo_tm: String::from("* Error de sintaxis: no se pudo generar código TM.\n"),
            mapa_memoria: vec![],
            total_instrucciones: 0,
        };
    };

    let inferred = inferir_tipos_variables(ast, lang);
    let declared = recolectar_tipos_declarados(ast);
    let mut gen = TmGen::new(inferred, declared, lang);
    // Prólogo estándar de Louden: mp = dMem[0], limpiar dMem[0] = 0
    gen.emit_rm("LD", 6, 0, 0, "cargar maxaddress desde loc 0");
    gen.emit_rm("ST", 0, 0, 0, "limpiar location 0");
    gen.gen_stmt(ast);
    gen.emit_ro("HALT", 0, 0, 0, "fin de ejecución");

    let mut mapa_memoria: Vec<MemVar> = gen
        .vars
        .iter()
        .map(|(k, &(loc, tp))| {
            let tipo_str = gen
                .declared_types
                .get(k)
                .cloned()
                .unwrap_or_else(|| tp.as_str().to_string());
            let sz = tamano_bytes_tipo(&tipo_str);
            MemVar {
                variable: k.clone(),
                location: loc,
                tipo: tipo_str,
                tamano_bytes: sz,
            }
        })
        .collect();
    mapa_memoria.sort_by_key(|m| m.location);

    let total_instrucciones = gen.lines.len();
    let mut out = if gen.uses_float {
        String::from("* Código Objeto para Máquina TM-FP (Tiny Machine + Extensión Punto Flotante)\n")
    } else {
        String::from("* Código Objeto para Máquina TM (Tiny Machine)\n")
    };
    out.push_str("* Generado por IDE Indómito (cgen)\n");
    if !gen.strings.is_empty() {
        out.push_str("* Tabla de cadenas estáticas (Unidad III - Datos Estáticos)\n");
        for (idx, s) in gen.strings.iter().enumerate() {
            let escaped = codificar_escapes_str_tm(s);
            out.push_str(&format!("* .STR {} \"{}\"\n", idx, escaped));
        }
    }
    for l in &gen.lines {
        out.push_str(l);
        out.push('\n');
    }

    TmCodeResult {
        success: true,
        codigo_tm: out,
        mapa_memoria,
        total_instrucciones,
    }
}
