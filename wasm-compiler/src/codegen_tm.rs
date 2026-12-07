use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use crate::parser::{self, AstNode};
use crate::lexer;
use crate::lang::Lenguaje;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MemVar {
    pub variable: String,
    pub location: usize,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TmCodeResult {
    pub success: bool,
    pub codigo_tm: String,
    pub mapa_memoria: Vec<MemVar>,
    pub total_instrucciones: usize,
}

struct TmGen {
    emit_loc: usize,
    high_emit_loc: usize,
    tmp_offset: isize,
    lines: Vec<String>,
    vars: HashMap<String, usize>,
    next_var_loc: usize,
}

impl TmGen {
    fn new() -> Self {
        Self {
            emit_loc: 0,
            high_emit_loc: 0,
            tmp_offset: 0,
            lines: Vec::new(),
            vars: HashMap::new(),
            next_var_loc: 0,
        }
    }

    fn get_var_loc(&mut self, name: &str) -> usize {
        if let Some(&loc) = self.vars.get(name) {
            loc
        } else {
            let l = self.next_var_loc;
            self.next_var_loc += 1;
            self.vars.insert(name.to_string(), l);
            l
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

    fn gen_expr(&mut self, nodo: &AstNode) {
        let name = &nodo.name;
        if name.starts_with("Número: ") {
            let val_str = name.replacen("Número: ", "", 1).trim().to_string();
            let val = val_str.split('.').next().unwrap_or("0").parse::<isize>().unwrap_or(0);
            self.emit_rm("LDC", 0, val, 0, "cargar constante");
            return;
        }
        if name.starts_with("Booleano: ") {
            let val = if name.contains("true") { 1 } else { 0 };
            self.emit_rm("LDC", 0, val, 0, "cargar booleano");
            return;
        }
        if name.starts_with("Identificador: ") {
            let id = name.replacen("Identificador: ", "", 1).trim().to_string();
            let loc = self.get_var_loc(&id) as isize;
            self.emit_rm("LD", 0, loc, 5, &format!("cargar id {}", id));
            return;
        }
        if name.starts_with("Agrupación") {
            if let Some(ch) = &nodo.children {
                if let Some(f) = ch.first() {
                    self.gen_expr(f);
                }
            }
            return;
        }
        if name.starts_with("Op Unaria") {
            if let Some(ch) = &nodo.children {
                if let Some(f) = ch.first() {
                    self.gen_expr(f);
                    if name.contains('-') {
                        self.emit_rm("LDC", 1, 0, 0, "0 para negación");
                        self.emit_ro("SUB", 0, 1, 0, "negativo unario");
                    } else if name.contains('!') {
                        self.emit_rm("JEQ", 0, 2, 7, "si 0 -> 1");
                        self.emit_rm("LDC", 0, 0, 0, "falso");
                        self.emit_rm("LDA", 7, 1, 7, "saltar");
                        self.emit_rm("LDC", 0, 1, 0, "verdadero");
                    }
                }
            }
            return;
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
        if let (Some(l), Some(r)) = (izq, der) {
            self.gen_expr(l);
            let tmp = self.tmp_offset;
            self.tmp_offset -= 1;
            self.emit_rm("ST", 0, tmp, 6, "op: guardar izq");
            self.gen_expr(r);
            self.tmp_offset += 1;
            self.emit_rm("LD", 1, tmp, 6, "op: cargar izq");

            if name.contains('+') {
                self.emit_ro("ADD", 0, 1, 0, "op +");
            } else if name.contains('-') {
                self.emit_ro("SUB", 0, 1, 0, "op -");
            } else if name.contains('*') {
                self.emit_ro("MUL", 0, 1, 0, "op *");
            } else if name.contains('/') {
                self.emit_ro("DIV", 0, 1, 0, "op /");
            } else if name.contains('%') {
                self.emit_ro("DIV", 2, 1, 0, "mod: cociente");
                self.emit_ro("MUL", 2, 2, 0, "mod: producto");
                self.emit_ro("SUB", 0, 1, 2, "mod: residuo");
            } else if name.starts_with("Potencia") || name.contains('^') {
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
            } else if name.contains("<=>") {
                self.emit_ro("SUB", 0, 1, 0, "op <=>");
                self.emit_rm("JLT", 0, 3, 7, "si < 0 -> -1");
                self.emit_rm("JEQ", 0, 4, 7, "si == 0 -> 0");
                self.emit_rm("LDC", 0, 1, 0, "mayor: 1");
                self.emit_rm("LDA", 7, 3, 7, "fin <=>");
                self.emit_rm("LDC", 0, -1, 0, "menor: -1");
                self.emit_rm("LDA", 7, 1, 7, "fin <=>");
                self.emit_rm("LDC", 0, 0, 0, "igual: 0");
            } else if name.contains("<=") {
                self.emit_ro("SUB", 0, 1, 0, "op <=");
                self.emit_rm("JLE", 0, 2, 7, "br si <=");
                self.emit_rm("LDC", 0, 0, 0, "falso");
                self.emit_rm("LDA", 7, 1, 7, "saltar");
                self.emit_rm("LDC", 0, 1, 0, "verdadero");
            } else if name.contains(">=") {
                self.emit_ro("SUB", 0, 1, 0, "op >=");
                self.emit_rm("JGE", 0, 2, 7, "br si >=");
                self.emit_rm("LDC", 0, 0, 0, "falso");
                self.emit_rm("LDA", 7, 1, 7, "saltar");
                self.emit_rm("LDC", 0, 1, 0, "verdadero");
            } else if name.contains("===") || name.contains("==") {
                self.emit_ro("SUB", 0, 1, 0, "op ==");
                self.emit_rm("JEQ", 0, 2, 7, "br si ==");
                self.emit_rm("LDC", 0, 0, 0, "falso");
                self.emit_rm("LDA", 7, 1, 7, "saltar");
                self.emit_rm("LDC", 0, 1, 0, "verdadero");
            } else if name.contains("!=") {
                self.emit_ro("SUB", 0, 1, 0, "op !=");
                self.emit_rm("JNE", 0, 2, 7, "br si !=");
                self.emit_rm("LDC", 0, 0, 0, "falso");
                self.emit_rm("LDA", 7, 1, 7, "saltar");
                self.emit_rm("LDC", 0, 1, 0, "verdadero");
            } else if name.contains('<') {
                self.emit_ro("SUB", 0, 1, 0, "op <");
                self.emit_rm("JLT", 0, 2, 7, "br si <");
                self.emit_rm("LDC", 0, 0, 0, "falso");
                self.emit_rm("LDA", 7, 1, 7, "saltar");
                self.emit_rm("LDC", 0, 1, 0, "verdadero");
            } else if name.contains('>') {
                self.emit_ro("SUB", 0, 1, 0, "op >");
                self.emit_rm("JGT", 0, 2, 7, "br si >");
                self.emit_rm("LDC", 0, 0, 0, "falso");
                self.emit_rm("LDA", 7, 1, 7, "saltar");
                self.emit_rm("LDC", 0, 1, 0, "verdadero");
            } else if name.contains("&&") {
                self.emit_ro("MUL", 0, 1, 0, "op &&");
            } else if name.contains("||") {
                self.emit_ro("ADD", 0, 1, 0, "op ||");
                self.emit_rm("JNE", 0, 2, 7, "br si != 0");
                self.emit_rm("LDC", 0, 0, 0, "falso");
                self.emit_rm("LDA", 7, 1, 7, "saltar");
                self.emit_rm("LDC", 0, 1, 0, "verdadero");
            }
        }
    }

    fn gen_stmt(&mut self, nodo: &AstNode) {
        let name = &nodo.name;

        if name.starts_with("Declaración Variable")
            || name.starts_with("Función: ")
            || name.starts_with("Clase: ")
            || name.starts_with("Directiva ")
            || name.starts_with("Visibilidad: ")
        {
            return;
        }

        if name.starts_with("Asignación:") {
            let id = name.replacen("Asignación:", "", 1).trim().to_string();
            let loc = self.get_var_loc(&id) as isize;
            if let Some(ch) = &nodo.children {
                if let Some(e) = ch.first() {
                    self.gen_expr(e);
                }
            }
            self.emit_rm("ST", 0, loc, 5, &format!("asignar a {}", id));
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
                let loc = self.get_var_loc(&id) as isize;
                if let Some(e) = expr_node {
                    self.gen_expr(e);
                }
                self.emit_rm("ST", 0, loc, 5, &format!("asignar a {}", id));
            }
            return;
        }

        if name.starts_with("Incremento") || name.starts_with("Decremento") {
            let is_inc = name.contains("++") || name.starts_with("Incremento");
            if let Some(ch) = &nodo.children {
                for c in ch {
                    if c.name.starts_with("Variable: ") {
                        let id = c.name.replacen("Variable: ", "", 1).trim().to_string();
                        let loc = self.get_var_loc(&id) as isize;
                        self.emit_rm("LD", 0, loc, 5, &format!("cargar {}", id));
                        self.emit_rm("LDC", 1, 1, 0, "const 1");
                        self.emit_ro(if is_inc { "ADD" } else { "SUB" }, 0, 0, 1, "inc/dec");
                        self.emit_rm("ST", 0, loc, 5, &format!("guardar {}", id));
                    }
                }
            }
            return;
        }

        if name == "Entrada (cin)" || name.starts_with("Sentencia IN") {
            if let Some(ch) = &nodo.children {
                for c in ch {
                    if c.name.starts_with("Destino:") || c.name.starts_with("ID: ") {
                        let id = if c.name.starts_with("Destino:") {
                            c.name.replacen("Destino:", "", 1).trim().to_string()
                        } else {
                            c.name.replacen("ID: ", "", 1).trim().to_string()
                        };
                        let loc = self.get_var_loc(&id) as isize;
                        self.emit_ro("IN", 0, 0, 0, &format!("leer entero -> {}", id));
                        self.emit_rm("ST", 0, loc, 5, &format!("guardar {}", id));
                    }
                }
            }
            return;
        }

        if name == "Salida (cout)" {
            if let Some(ch) = &nodo.children {
                for e in ch {
                    if !e.name.starts_with("Cadena:") {
                        self.gen_expr(e);
                        self.emit_ro("OUT", 0, 0, 0, "escribir entero");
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
                self.gen_expr(c);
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
                self.gen_expr(c);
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
                self.gen_expr(c);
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

    let mut gen = TmGen::new();
    // Prólogo estándar de Louden: mp = dMem[0], limpiar dMem[0] = 0
    gen.emit_rm("LD", 6, 0, 0, "cargar maxaddress desde loc 0");
    gen.emit_rm("ST", 0, 0, 0, "limpiar location 0");
    gen.gen_stmt(ast);
    gen.emit_ro("HALT", 0, 0, 0, "fin de ejecución");

    let mut mapa_memoria: Vec<MemVar> = gen
        .vars
        .iter()
        .map(|(k, &v)| MemVar {
            variable: k.clone(),
            location: v,
        })
        .collect();
    mapa_memoria.sort_by_key(|m| m.location);

    let total_instrucciones = gen.lines.len();
    let mut out = String::from("* Código Objeto para Máquina TM (Tiny Machine)\n");
    out.push_str("* Generado por IDE Indómito (cgen)\n");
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
