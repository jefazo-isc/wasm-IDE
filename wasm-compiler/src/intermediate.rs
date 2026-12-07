use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use crate::parser::{self, AstNode};
use crate::lexer;
use crate::lang::Lenguaje;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Cuadruplo {
    pub idx: usize,
    pub op: String,
    pub arg1: String,
    pub arg2: String,
    pub res: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Triplo {
    pub idx: usize,
    pub op: String,
    pub arg1: String,
    pub arg2: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BackpatchReport {
    pub instrucciones: Vec<String>,
    pub eventos: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IntermediateReport {
    pub success: bool,
    pub tac: String,
    pub cuadruplos: Vec<Cuadruplo>,
    pub triplos: Vec<Triplo>,
    pub polaca: Vec<String>,
    pub codigo_p: Vec<String>,
    pub corto_circuito: Vec<String>,
    pub backpatching: BackpatchReport,
}

fn extraer_asignacion(nodo: &AstNode) -> Option<(String, Option<&AstNode>)> {
    let name = &nodo.name;
    if name.starts_with("Asignación:") {
        let var = name.replacen("Asignación:", "", 1).trim().to_string();
        let expr = nodo.children.as_ref().and_then(|ch| ch.first());
        return Some((var, expr));
    }
    if name.starts_with("Asignación") {
        let mut destino = String::new();
        let mut expr: Option<&AstNode> = None;
        if let Some(children) = &nodo.children {
            for c in children {
                if c.name.starts_with("Variable: ") {
                    destino = c.name.replacen("Variable: ", "", 1).trim().to_string();
                } else if c.name == "Valor" {
                    if let Some(vals) = &c.children {
                        expr = vals.first();
                    }
                }
            }
        }
        if !destino.is_empty() {
            return Some((destino, expr));
        }
    }
    None
}

fn extraer_destinos_entrada(nodo: &AstNode) -> Option<Vec<String>> {
    if nodo.name == "Entrada (cin)" || nodo.name.starts_with("Sentencia IN") {
        let mut dests = Vec::new();
        if let Some(ch) = &nodo.children {
            for c in ch {
                if c.name.starts_with("Destino:") {
                    dests.push(c.name.replacen("Destino:", "", 1).trim().to_string());
                } else if c.name.starts_with("ID: ") {
                    dests.push(c.name.replacen("ID: ", "", 1).trim().to_string());
                }
            }
        }
        return Some(dests);
    }
    None
}

fn extraer_inc_dec(nodo: &AstNode) -> Option<(String, &'static str)> {
    if nodo.name.starts_with("Incremento") || nodo.name.starts_with("Decremento") {
        let op = if nodo.name.contains("++") || nodo.name.starts_with("Incremento") {
            "+"
        } else {
            "-"
        };
        if let Some(children) = &nodo.children {
            for c in children {
                if c.name.starts_with("Variable: ") {
                    return Some((c.name.replacen("Variable: ", "", 1).trim().to_string(), op));
                }
            }
        }
    }
    None
}

fn extraer_op_binario(name: &str) -> &'static str {
    if name.starts_with("Potencia") {
        return "^";
    }
    if name.starts_with("Operación Append") {
        return "<<";
    }
    if name.starts_with("Operación Aditiva") {
        return if name.contains('+') { "+" } else { "-" };
    }
    if name.starts_with("Operación Multiplicativa") {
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

struct CodeGen {
    temp_counter: usize,
    label_counter: usize,
    output: String,
}

impl CodeGen {
    fn new() -> Self {
        Self {
            temp_counter: 1,
            label_counter: 1,
            output: String::from("--- GENERACIÓN DE CÓDIGO INTERMEDIO (3 Direcciones - Basado en AST) ---\n\n"),
        }
    }

    /// newtemp(): Genera secuencialmente t1, t2, t3, ... para resultados intermedios
    fn new_temp(&mut self) -> String {
        let t = format!("t{}", self.temp_counter);
        self.temp_counter += 1;
        t
    }

    /// newlabel(): Genera etiquetas secuenciales L1, L2, L3, ... para estructuras de control y saltos
    fn new_label(&mut self) -> String {
        let l = format!("L{}", self.label_counter);
        self.label_counter += 1;
        l
    }

    fn emit(&mut self, s: &str) {
        self.output.push_str(s);
        self.output.push('\n');
    }

    /// Recorrido en Postorden del subárbol de expresiones
    /// Estructura fundamental: x = y op z o copias x = y
    fn generar_expresion(&mut self, nodo: &AstNode) -> String {
        let name = &nodo.name;

        // 1. Constantes y Variables (Hojas)
        if name.starts_with("Número: ") {
            return name.replacen("Número: ", "", 1).trim().to_string();
        }

        if name.starts_with("Booleano: ") {
            return name.replacen("Booleano: ", "", 1).trim().to_string();
        }

        if name.starts_with("Identificador: ") {
            return name.replacen("Identificador: ", "", 1).trim().to_string();
        }

        if name.starts_with("Cadena: ") {
            return name.replacen("Cadena: ", "", 1).trim().to_string();
        }

        if name.starts_with("Símbolo: ") {
            return name.replacen("Símbolo: ", "", 1).trim().to_string();
        }

        if name.starts_with("Nil:") {
            return "nil".to_string();
        }

        if name.starts_with("Método (.") {
            if let Some(children) = &nodo.children {
                if let Some(recv) = children.first() {
                    let r = self.generar_expresion(recv);
                    let m = name.trim_start_matches("Método (.").trim_end_matches(')');
                    let t = self.new_temp();
                    self.emit(&format!("{} = call {}.{}", t, r, m));
                    return t;
                }
            }
            return String::new();
        }

        if name.starts_with("Llamada: ") {
            let fname = name.replacen("Llamada: ", "", 1).trim().to_string();
            let t = self.new_temp();
            self.emit(&format!("{} = call {}", t, fname));
            return t;
        }

        // 2. Agrupación ( )
        if name.starts_with("Agrupación") {
            if let Some(children) = &nodo.children {
                if let Some(child) = children.first() {
                    return self.generar_expresion(child);
                }
            }
            return String::new();
        }

        // 3. Operación Unaria (!, -, ++, --)
        if name.starts_with("Op Unaria") {
            if let Some(children) = &nodo.children {
                if let Some(hijo) = children.first() {
                    let operando = self.generar_expresion(hijo);
                    let temp = self.new_temp();
                    if name.contains("!") {
                        self.emit(&format!("{} = !{}", temp, operando));
                    } else if name.contains("-") {
                        self.emit(&format!("{} = -{}", temp, operando));
                    } else if name.contains("++") {
                        self.emit(&format!("{} = {} + 1", temp, operando));
                    } else if name.contains("--") {
                        self.emit(&format!("{} = {} - 1", temp, operando));
                    }
                    return temp;
                }
            }
            return String::new();
        }

        // 4. Operaciones Binarias (Aritméticas, Relacionales y Lógicas)
        let op_simbolo = extraer_op_binario(name);

        if !op_simbolo.is_empty() {
            let mut arg1 = String::new();
            let mut arg2 = String::new();

            if let Some(children) = &nodo.children {
                for c in children {
                    if c.name == "Izq" || c.name == "Base" {
                        if let Some(gc) = &c.children {
                            if let Some(sub) = gc.first() {
                                arg1 = self.generar_expresion(sub);
                            }
                        }
                    } else if c.name == "Der" || c.name == "Exponente" {
                        if let Some(gc) = &c.children {
                            if let Some(sub) = gc.first() {
                                arg2 = self.generar_expresion(sub);
                            }
                        }
                    }
                }
            }

            // Forma fundamental de 3 direcciones: x = y op z
            let temp = self.new_temp();
            self.emit(&format!("{} = {} {} {}", temp, arg1, op_simbolo, arg2));
            return temp;
        }

        String::new()
    }

    /// Recorrido de Sentencias del AST y generación de saltos condicionales
    fn generar_sentencia(&mut self, nodo: &AstNode) {
        let name = &nodo.name;
        let linea = if nodo.linea > 0 { nodo.linea } else { 1 };

        // 1. Asignación unificada (C, TINY, Python, Ruby)
        if let Some((destino, exp_opt)) = extraer_asignacion(nodo) {
            if let Some(exp_node) = exp_opt {
                self.emit(&format!("; Línea {}", linea));
                let valor = self.generar_expresion(exp_node);
                self.emit(&format!("{} = {}\n", destino, valor));
            }
            return;
        }

        // 2. Incremento / Decremento
        if let Some((var_id, op)) = extraer_inc_dec(nodo) {
            let temp = self.new_temp();
            self.emit(&format!("; Línea {}", linea));
            self.emit(&format!("{} = {} {} 1", temp, var_id, op));
            self.emit(&format!("{} = {}\n", var_id, temp));
            return;
        }

        // 3. Entrada estándar unificada (cin / read / input / gets)
        if let Some(dests) = extraer_destinos_entrada(nodo) {
            for id in dests {
                self.emit(&format!("; Línea {}", linea));
                self.emit(&format!("READ {}\n", id));
            }
            return;
        }

        // 4. Sentencia OUT (cout)
        if name.starts_with("Salida (cout)") {
            if let Some(children) = &nodo.children {
                self.emit(&format!("; Línea {}", linea));
                for c in children {
                    if c.name.starts_with("Cadena: ") {
                        let cad = c.name.replacen("Cadena: ", "", 1);
                        self.emit(&format!("WRITE {}", cad));
                    } else {
                        let val = self.generar_expresion(c);
                        self.emit(&format!("WRITE {}", val));
                    }
                }
                self.emit("");
            }
            return;
        }

        // 5. Sentencia IF (con o sin ELSE)
        if name.starts_with("Sentencia IF") {
            let l_else = self.new_label();
            let l_end = self.new_label();
            let mut tiene_else = false;

            self.emit(&format!("; Estructura IF (Línea {})", linea));

            if let Some(children) = &nodo.children {
                // Condición
                for c in children {
                    if c.name == "Condición" {
                        if let Some(cond_nodes) = &c.children {
                            if let Some(cond_exp) = cond_nodes.first() {
                                let cond_res = self.generar_expresion(cond_exp);
                                self.emit(&format!("if_false {} goto {}", cond_res, l_else));
                            }
                        }
                    }
                }

                // THEN
                for c in children {
                    if c.name == "Bloque THEN" {
                        if let Some(then_stmts) = &c.children {
                            for s in then_stmts {
                                self.generar_sentencia(s);
                            }
                        }
                    }
                }

                // Revisar si hay ELSE
                for c in children {
                    if c.name == "Bloque ELSE" {
                        tiene_else = true;
                    }
                }

                if tiene_else {
                    self.emit(&format!("goto {}", l_end));
                    self.emit(&format!("{}:", l_else));
                    for c in children {
                        if c.name == "Bloque ELSE" {
                            if let Some(else_stmts) = &c.children {
                                for s in else_stmts {
                                    self.generar_sentencia(s);
                                }
                            }
                        }
                    }
                    self.emit(&format!("{}:\n", l_end));
                } else {
                    self.emit(&format!("{}:\n", l_else));
                }
            }
            return;
        }

        // 6. Bucle WHILE
        if name.starts_with("Bucle WHILE") {
            let l_start = self.new_label();
            let l_end = self.new_label();

            self.emit(&format!("; Bucle WHILE (Línea {})", linea));
            self.emit(&format!("{}:", l_start));

            if let Some(children) = &nodo.children {
                // Condición
                for c in children {
                    if c.name == "Condición" {
                        if let Some(cond_nodes) = &c.children {
                            if let Some(cond_exp) = cond_nodes.first() {
                                let cond_res = self.generar_expresion(cond_exp);
                                self.emit(&format!("if_false {} goto {}", cond_res, l_end));
                            }
                        }
                    }
                }

                // Cuerpo
                for c in children {
                    if c.name == "Cuerpo" {
                        if let Some(cuerpo_stmts) = &c.children {
                            for s in cuerpo_stmts {
                                self.generar_sentencia(s);
                            }
                        }
                    }
                }
            }

            self.emit(&format!("goto {}", l_start));
            self.emit(&format!("{}:\n", l_end));
            return;
        }

        // 7. Bucle DO-UNTIL / DO-WHILE
        if name.starts_with("Bucle DO-") {
            let l_start = self.new_label();
            let es_until = name.contains("UNTIL");

            self.emit(&format!("; {} (Línea {})", name, linea));
            self.emit(&format!("{}:", l_start));

            if let Some(children) = &nodo.children {
                // Cuerpo
                for c in children {
                    if c.name == "Cuerpo" {
                        if let Some(cuerpo_stmts) = &c.children {
                            for s in cuerpo_stmts {
                                self.generar_sentencia(s);
                            }
                        }
                    }
                }

                // Condición
                for c in children {
                    if c.name == "Condición" {
                        if let Some(cond_nodes) = &c.children {
                            if let Some(cond_exp) = cond_nodes.first() {
                                let cond_res = self.generar_expresion(cond_exp);
                                if es_until {
                                    // until se repite MIENTRAS sea falso (sale cuando es verdadero)
                                    self.emit(&format!("if_false {} goto {}\n", cond_res, l_start));
                                } else {
                                    // while se repite MIENTRAS sea verdadero
                                    self.emit(&format!("if {} goto {}\n", cond_res, l_start));
                                }
                            }
                        }
                    }
                }
            }
            return;
        }

        // Recorrer hijos generales
        if let Some(children) = &nodo.children {
            for child in children {
                self.generar_sentencia(child);
            }
        }
    }
}

pub fn generar(codigo: &str) -> String {
    generar_con_lenguaje(codigo, Lenguaje::C)
}

pub fn generar_con_lenguaje(codigo: &str, lang: Lenguaje) -> String {
    if lang == Lenguaje::Html {
        return format!("--- CÓDIGO INTERMEDIO HTML (Normalizado) ---\n\n{}", codigo.lines().map(|l| l.trim()).filter(|l| !l.is_empty()).collect::<Vec<_>>().join(" "));
    }
    let result_lexer = lexer::analizar_con_lenguaje(codigo, lang);
    let mut p = parser::Parser::new(result_lexer.tokens);
    let result_parser = p.parse_con_lenguaje(lang);

    if let Some(ast) = result_parser.tree.as_ref() {
        let mut gen = CodeGen::new();
        gen.generar_sentencia(ast);
        gen.emit("halt");
        gen.output.push_str("; Generación finalizada exitosamente.\n");
        return gen.output;
    }

    String::from("Error: No se pudo generar el Árbol de Sintaxis Abstracta (AST) para el código intermedio.\n")
}

pub fn generar_avanzado(codigo: &str, lang: Lenguaje) -> IntermediateReport {
    if lang == Lenguaje::Html {
        let norm = codigo.lines().map(|l| l.trim()).filter(|l| !l.is_empty()).collect::<Vec<_>>().join(" ");
        return IntermediateReport {
            success: true,
            tac: norm.clone(),
            cuadruplos: vec![],
            triplos: vec![],
            polaca: vec![norm],
            codigo_p: vec![],
            corto_circuito: vec![],
            backpatching: BackpatchReport { instrucciones: vec![], eventos: vec![] },
        };
    }

    let result_lexer = lexer::analizar_con_lenguaje(codigo, lang);
    let mut p = parser::Parser::new(result_lexer.tokens);
    let result_parser = p.parse_con_lenguaje(lang);

    let Some(ast) = result_parser.tree.as_ref() else {
        return IntermediateReport {
            success: false,
            tac: String::from("Error: No se pudo generar el AST."),
            cuadruplos: vec![],
            triplos: vec![],
            polaca: vec![],
            codigo_p: vec![],
            corto_circuito: vec![],
            backpatching: BackpatchReport { instrucciones: vec![], eventos: vec![] },
        };
    };

    let mut gen = CodeGen::new();
    gen.generar_sentencia(ast);
    gen.emit("halt");
    gen.output.push_str("; Generación finalizada exitosamente.\n");
    let tac = gen.output;

    let (cuadruplos, triplos) = construir_tuplas_desde_tac(&tac);

    let mut polaca = Vec::new();
    generar_polaca_ast(ast, &mut polaca);

    let mut pcode_gen = PCodeGen::new();
    pcode_gen.generar(ast);
    pcode_gen.emit("stp");

    let mut sc_gen = ShortCircuitGen::new();
    sc_gen.generar(ast);

    let mut bp_gen = BackpatchGen::new();
    bp_gen.generar(ast);
    let next = bp_gen.nextinstr();
    bp_gen.emit("halt");
    let end_idx = bp_gen.nextinstr() - 1;
    let _ = next;
    let bp_report = bp_gen.finalizar(end_idx);

    IntermediateReport {
        success: true,
        tac,
        cuadruplos,
        triplos,
        polaca,
        codigo_p: pcode_gen.code,
        corto_circuito: sc_gen.code,
        backpatching: bp_report,
    }
}

fn construir_tuplas_desde_tac(tac: &str) -> (Vec<Cuadruplo>, Vec<Triplo>) {
    let mut cuadruplos = Vec::new();
    let mut triplos = Vec::new();
    let mut temp_to_idx: HashMap<String, String> = HashMap::new();

    let resolve_triplo = |arg: &str, map: &HashMap<String, String>| -> String {
        if let Some(idx) = map.get(arg) {
            idx.clone()
        } else {
            arg.to_string()
        }
    };

    for raw in tac.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with("---") || line.starts_with("Generación finalizada") {
            continue;
        }
        let idx = cuadruplos.len();

        if line.ends_with(':') {
            let lbl = line.trim_end_matches(':').to_string();
            cuadruplos.push(Cuadruplo { idx, op: "label".into(), arg1: lbl.clone(), arg2: "-".into(), res: "-".into() });
            triplos.push(Triplo { idx, op: "label".into(), arg1: lbl, arg2: "-".into() });
        } else if let Some(rest) = line.strip_prefix("if_false ") {
            if let Some((cond, lbl)) = rest.split_once(" goto ") {
                let c_trim = cond.trim();
                cuadruplos.push(Cuadruplo { idx, op: "if_false".into(), arg1: c_trim.into(), arg2: "-".into(), res: lbl.trim().into() });
                triplos.push(Triplo { idx, op: "if_false".into(), arg1: resolve_triplo(c_trim, &temp_to_idx), arg2: lbl.trim().into() });
            }
        } else if let Some(rest) = line.strip_prefix("if ") {
            if let Some((cond, lbl)) = rest.split_once(" goto ") {
                let c_trim = cond.trim();
                cuadruplos.push(Cuadruplo { idx, op: "if_true".into(), arg1: c_trim.into(), arg2: "-".into(), res: lbl.trim().into() });
                triplos.push(Triplo { idx, op: "if_true".into(), arg1: resolve_triplo(c_trim, &temp_to_idx), arg2: lbl.trim().into() });
            }
        } else if let Some(lbl) = line.strip_prefix("goto ") {
            cuadruplos.push(Cuadruplo { idx, op: "goto".into(), arg1: "-".into(), arg2: "-".into(), res: lbl.trim().into() });
            triplos.push(Triplo { idx, op: "goto".into(), arg1: lbl.trim().into(), arg2: "-".into() });
        } else if let Some(arg) = line.strip_prefix("READ ").or_else(|| line.strip_prefix("read ")) {
            cuadruplos.push(Cuadruplo { idx, op: "read".into(), arg1: "-".into(), arg2: "-".into(), res: arg.trim().into() });
            triplos.push(Triplo { idx, op: "read".into(), arg1: arg.trim().into(), arg2: "-".into() });
        } else if let Some(arg) = line.strip_prefix("WRITE ").or_else(|| line.strip_prefix("write ")) {
            let a = arg.trim();
            cuadruplos.push(Cuadruplo { idx, op: "write".into(), arg1: a.into(), arg2: "-".into(), res: "-".into() });
            triplos.push(Triplo { idx, op: "write".into(), arg1: resolve_triplo(a, &temp_to_idx), arg2: "-".into() });
        } else if line == "halt" {
            cuadruplos.push(Cuadruplo { idx, op: "halt".into(), arg1: "-".into(), arg2: "-".into(), res: "-".into() });
            triplos.push(Triplo { idx, op: "halt".into(), arg1: "-".into(), arg2: "-".into() });
        } else if let Some((lhs, rhs)) = line.split_once(" = ") {
            let lhs = lhs.trim();
            let parts: Vec<&str> = rhs.trim().split_whitespace().collect();
            if parts.len() == 3 {
                cuadruplos.push(Cuadruplo { idx, op: parts[1].into(), arg1: parts[0].into(), arg2: parts[2].into(), res: lhs.into() });
                triplos.push(Triplo { idx, op: parts[1].into(), arg1: resolve_triplo(parts[0], &temp_to_idx), arg2: resolve_triplo(parts[2], &temp_to_idx) });
            } else {
                cuadruplos.push(Cuadruplo { idx, op: ":=".into(), arg1: rhs.trim().into(), arg2: "-".into(), res: lhs.into() });
                triplos.push(Triplo { idx, op: ":=".into(), arg1: lhs.into(), arg2: resolve_triplo(rhs.trim(), &temp_to_idx) });
            }
            if lhs.starts_with('t') && lhs[1..].chars().all(|c| c.is_ascii_digit()) {
                temp_to_idx.insert(lhs.to_string(), format!("({})", idx));
            }
        }
    }

    (cuadruplos, triplos)
}

fn extraer_polaca_expr(nodo: &AstNode) -> String {
    let name = &nodo.name;
    if name.starts_with("Número: ") {
        return name.replacen("Número: ", "", 1).trim().to_string();
    }
    if name.starts_with("Booleano: ") {
        return name.replacen("Booleano: ", "", 1).trim().to_string();
    }
    if name.starts_with("Identificador: ") {
        return name.replacen("Identificador: ", "", 1).trim().to_string();
    }
    if name.starts_with("Cadena: ") {
        return name.replacen("Cadena: ", "", 1).trim().to_string();
    }
    if name.starts_with("Símbolo: ") {
        return name.replacen("Símbolo: ", "", 1).trim().to_string();
    }
    if name.starts_with("Agrupación") {
        if let Some(ch) = &nodo.children {
            if let Some(first) = ch.first() {
                return extraer_polaca_expr(first);
            }
        }
        return String::new();
    }
    if name.starts_with("Op Unaria") {
        if let Some(ch) = &nodo.children {
            if let Some(first) = ch.first() {
                let s = extraer_polaca_expr(first);
                let op = if name.contains("!") { "!" } else { "neg" };
                return format!("{} {}", s, op);
            }
        }
    }
    let op_str = extraer_op_binario(name);
    if !op_str.is_empty() {
        if let Some(ch) = &nodo.children {
            let mut izq = String::new();
            let mut der = String::new();
            for c in ch {
                if c.name == "Izq" || c.name == "Base" {
                    if let Some(gc) = &c.children {
                        if let Some(sub) = gc.first() { izq = extraer_polaca_expr(sub); }
                    }
                } else if c.name == "Der" || c.name == "Exponente" {
                    if let Some(gc) = &c.children {
                        if let Some(sub) = gc.first() { der = extraer_polaca_expr(sub); }
                    }
                }
            }
            if !izq.is_empty() && !der.is_empty() {
                return format!("{} {} {}", izq, der, op_str);
            }
        }
    }
    String::new()
}

fn generar_polaca_ast(nodo: &AstNode, out: &mut Vec<String>) {
    let name = &nodo.name;
    if let Some((var, expr_opt)) = extraer_asignacion(nodo) {
        if let Some(expr) = expr_opt {
            let rpn = extraer_polaca_expr(expr);
            if !rpn.is_empty() {
                out.push(format!("{} {} :=", var, rpn));
            }
        }
        return;
    }
    if let Some((var, op)) = extraer_inc_dec(nodo) {
        out.push(format!("{} {} 1 {} :=", var, var, op));
        return;
    }
    if let Some(dests) = extraer_destinos_entrada(nodo) {
        for d in dests {
            out.push(format!("{} read", d));
        }
        return;
    }
    if name == "Salida (cout)" {
        if let Some(ch) = &nodo.children {
            for e in ch {
                let rpn = extraer_polaca_expr(e);
                if !rpn.is_empty() {
                    out.push(format!("{} write", rpn));
                }
            }
        }
        return;
    }
    if let Some(ch) = &nodo.children {
        for c in ch {
            generar_polaca_ast(c, out);
        }
    }
}

struct PCodeGen {
    label_counter: usize,
    code: Vec<String>,
}

impl PCodeGen {
    fn new() -> Self {
        Self { label_counter: 1, code: Vec::new() }
    }
    fn new_label(&mut self) -> String {
        let l = format!("L{}", self.label_counter);
        self.label_counter += 1;
        l
    }
    fn emit(&mut self, inst: &str) {
        self.code.push(inst.to_string());
    }
    fn gen_expr(&mut self, nodo: &AstNode) {
        let name = &nodo.name;
        if name.starts_with("Número: ") {
            self.emit(&format!("ldc {}", name.replacen("Número: ", "", 1).trim()));
            return;
        }
        if name.starts_with("Booleano: ") {
            let v = if name.contains("true") { "1" } else { "0" };
            self.emit(&format!("ldc {}", v));
            return;
        }
        if name.starts_with("Identificador: ") {
            self.emit(&format!("lod {}", name.replacen("Identificador: ", "", 1).trim()));
            return;
        }
        if name.starts_with("Cadena: ") {
            self.emit(&format!("ldc {}", name.replacen("Cadena: ", "", 1).trim()));
            return;
        }
        if name.starts_with("Agrupación") {
            if let Some(ch) = &nodo.children {
                if let Some(f) = ch.first() { self.gen_expr(f); }
            }
            return;
        }
        if name.starts_with("Op Unaria") {
            if let Some(ch) = &nodo.children {
                if let Some(f) = ch.first() {
                    self.gen_expr(f);
                    if name.contains('!') { self.emit("not"); }
                    else if name.contains('-') { self.emit("neg"); }
                }
            }
            return;
        }
        if let Some(ch) = &nodo.children {
            for c in ch {
                if c.name == "Izq" || c.name == "Base" {
                    if let Some(gc) = &c.children {
                        if let Some(s) = gc.first() { self.gen_expr(s); }
                    }
                }
            }
            for c in ch {
                if c.name == "Der" || c.name == "Exponente" {
                    if let Some(gc) = &c.children {
                        if let Some(s) = gc.first() { self.gen_expr(s); }
                    }
                }
            }
        }
        match extraer_op_binario(name) {
            "+" => self.emit("adi"),
            "-" => self.emit("sbi"),
            "*" => self.emit("mpi"),
            "/" => self.emit("dvi"),
            "%" => self.emit("mod"),
            "^" => self.emit("pow"),
            "<=" => self.emit("leq"),
            ">=" => self.emit("geq"),
            "==" | "===" => self.emit("equ"),
            "!=" => self.emit("neq"),
            "<=>" => self.emit("cmp"),
            "<" => self.emit("les"),
            ">" => self.emit("grt"),
            "&&" => self.emit("and"),
            "||" => self.emit("ior"),
            _ => {}
        }
    }
    fn generar(&mut self, nodo: &AstNode) {
        let name = &nodo.name;
        if let Some((var, expr_opt)) = extraer_asignacion(nodo) {
            self.emit(&format!("lda {}", var));
            if let Some(e) = expr_opt {
                self.gen_expr(e);
            }
            self.emit("sto");
            return;
        }
        if let Some((var, op)) = extraer_inc_dec(nodo) {
            self.emit(&format!("lda {}", var));
            self.emit(&format!("lod {}", var));
            self.emit("ldc 1");
            self.emit(if op == "+" { "adi" } else { "sbi" });
            self.emit("sto");
            return;
        }
        if let Some(dests) = extraer_destinos_entrada(nodo) {
            for var in dests {
                self.emit(&format!("lda {}", var));
                self.emit("rdi");
                self.emit("sto");
            }
            return;
        }
        if name == "Salida (cout)" {
            if let Some(ch) = &nodo.children {
                for e in ch {
                    self.gen_expr(e);
                    self.emit("wri");
                }
            }
            return;
        }
        if name == "Sentencia IF" {
            let l_else = self.new_label();
            let l_end = self.new_label();
            let mut has_else = false;
            if let Some(ch) = &nodo.children {
                for c in ch {
                    if c.name == "Condición" {
                        if let Some(gc) = &c.children {
                            if let Some(e) = gc.first() { self.gen_expr(e); }
                        }
                        self.emit(&format!("fjp {}", l_else));
                    } else if c.name == "Bloque THEN" {
                        if let Some(gc) = &c.children {
                            for s in gc { self.generar(s); }
                        }
                    } else if c.name == "Bloque ELSE" {
                        has_else = true;
                        self.emit(&format!("ujp {}", l_end));
                        self.emit(&format!("lab {}", l_else));
                        if let Some(gc) = &c.children {
                            for s in gc { self.generar(s); }
                        }
                    }
                }
            }
            if has_else {
                self.emit(&format!("lab {}", l_end));
            } else {
                self.emit(&format!("lab {}", l_else));
            }
            return;
        }
        if name == "Bucle WHILE" {
            let l_start = self.new_label();
            let l_end = self.new_label();
            self.emit(&format!("lab {}", l_start));
            if let Some(ch) = &nodo.children {
                for c in ch {
                    if c.name == "Condición" {
                        if let Some(gc) = &c.children {
                            if let Some(e) = gc.first() { self.gen_expr(e); }
                        }
                        self.emit(&format!("fjp {}", l_end));
                    } else if c.name == "Cuerpo" {
                        if let Some(gc) = &c.children {
                            for s in gc { self.generar(s); }
                        }
                    }
                }
            }
            self.emit(&format!("ujp {}", l_start));
            self.emit(&format!("lab {}", l_end));
            return;
        }
        if name.starts_with("Bucle DO-") {
            let es_until = name.contains("UNTIL");
            let l_start = self.new_label();
            self.emit(&format!("lab {}", l_start));
            if let Some(ch) = &nodo.children {
                for c in ch {
                    if c.name == "Cuerpo" {
                        if let Some(gc) = &c.children {
                            for s in gc { self.generar(s); }
                        }
                    } else if c.name == "Condición" {
                        if let Some(gc) = &c.children {
                            if let Some(e) = gc.first() { self.gen_expr(e); }
                        }
                        self.emit(&format!("{} {}", if es_until { "fjp" } else { "tjp" }, l_start));
                    }
                }
            }
            return;
        }
        if let Some(ch) = &nodo.children {
            for c in ch { self.generar(c); }
        }
    }
}

struct ShortCircuitGen {
    label_counter: usize,
    temp_counter: usize,
    code: Vec<String>,
}

impl ShortCircuitGen {
    fn new() -> Self {
        Self { label_counter: 1, temp_counter: 1, code: Vec::new() }
    }
    fn new_label(&mut self) -> String {
        let l = format!("L{}", self.label_counter);
        self.label_counter += 1;
        l
    }
    fn new_temp(&mut self) -> String {
        let t = format!("t{}", self.temp_counter);
        self.temp_counter += 1;
        t
    }
    fn gen_atom(&mut self, nodo: &AstNode) -> String {
        let name = &nodo.name;
        if name.starts_with("Número: ") { return name.replacen("Número: ", "", 1).trim().to_string(); }
        if name.starts_with("Booleano: ") { return name.replacen("Booleano: ", "", 1).trim().to_string(); }
        if name.starts_with("Identificador: ") { return name.replacen("Identificador: ", "", 1).trim().to_string(); }
        if name.starts_with("Cadena: ") { return name.replacen("Cadena: ", "", 1).trim().to_string(); }
        if name.starts_with("Símbolo: ") { return name.replacen("Símbolo: ", "", 1).trim().to_string(); }
        if name.starts_with("Agrupación") {
            if let Some(ch) = &nodo.children {
                if let Some(f) = ch.first() { return self.gen_atom(f); }
            }
        }
        if name.starts_with("Op Unaria") {
            if let Some(ch) = &nodo.children {
                if let Some(f) = ch.first() {
                    let s = self.gen_atom(f);
                    let t = self.new_temp();
                    let op = if name.contains('!') { "!" } else { "-" };
                    self.code.push(format!("{} = {}{}", t, op, s));
                    return t;
                }
            }
        }
        if let Some(ch) = &nodo.children {
            let mut l = String::new();
            let mut r = String::new();
            for c in ch {
                if c.name == "Izq" || c.name == "Base" {
                    if let Some(gc) = &c.children { if let Some(s) = gc.first() { l = self.gen_atom(s); } }
                } else if c.name == "Der" || c.name == "Exponente" {
                    if let Some(gc) = &c.children { if let Some(s) = gc.first() { r = self.gen_atom(s); } }
                }
            }
            let op_found = extraer_op_binario(name);
            let op = if op_found.is_empty() { "+" } else { op_found };
            let t = self.new_temp();
            self.code.push(format!("{} = {} {} {}", t, l, op, r));
            return t;
        }
        "0".to_string()
    }
    fn gen_bool(&mut self, nodo: &AstNode, l_true: &str, l_false: &str) {
        let name = &nodo.name;
        if name.starts_with("Agrupación") {
            if let Some(ch) = &nodo.children {
                if let Some(f) = ch.first() { self.gen_bool(f, l_true, l_false); }
            }
            return;
        }
        if name.starts_with("Op Unaria") && name.contains('!') {
            if let Some(ch) = &nodo.children {
                if let Some(f) = ch.first() { self.gen_bool(f, l_false, l_true); }
            }
            return;
        }
        if name.starts_with("Booleano:") {
            let target = if name.contains("true") { l_true } else { l_false };
            self.code.push(format!("goto {}", target));
            return;
        }
        if name.contains("&&") {
            let l_mid = self.new_label();
            if let Some(ch) = &nodo.children {
                for c in ch {
                    if c.name == "Izq" {
                        if let Some(gc) = &c.children { if let Some(s) = gc.first() { self.gen_bool(s, &l_mid, l_false); } }
                    }
                }
                self.code.push(format!("{}:", l_mid));
                for c in ch {
                    if c.name == "Der" {
                        if let Some(gc) = &c.children { if let Some(s) = gc.first() { self.gen_bool(s, l_true, l_false); } }
                    }
                }
            }
            return;
        }
        if name.contains("||") {
            let l_mid = self.new_label();
            if let Some(ch) = &nodo.children {
                for c in ch {
                    if c.name == "Izq" {
                        if let Some(gc) = &c.children { if let Some(s) = gc.first() { self.gen_bool(s, l_true, &l_mid); } }
                    }
                }
                self.code.push(format!("{}:", l_mid));
                for c in ch {
                    if c.name == "Der" {
                        if let Some(gc) = &c.children { if let Some(s) = gc.first() { self.gen_bool(s, l_true, l_false); } }
                    }
                }
            }
            return;
        }
        if name.starts_with("Operación Relacional:") {
            let mut l = String::new();
            let mut r = String::new();
            if let Some(ch) = &nodo.children {
                for c in ch {
                    if c.name == "Izq" {
                        if let Some(gc) = &c.children { if let Some(s) = gc.first() { l = self.gen_atom(s); } }
                    } else if c.name == "Der" {
                        if let Some(gc) = &c.children { if let Some(s) = gc.first() { r = self.gen_atom(s); } }
                    }
                }
            }
            let op = name.split(':').nth(1).unwrap_or("==").trim();
            self.code.push(format!("if {} {} {} goto {}", l, op, r, l_true));
            self.code.push(format!("goto {}", l_false));
            return;
        }
        let v = self.gen_atom(nodo);
        self.code.push(format!("if {} != 0 goto {}", v, l_true));
        self.code.push(format!("goto {}", l_false));
    }
    fn generar(&mut self, nodo: &AstNode) {
        let name = &nodo.name;
        if let Some((var, expr_opt)) = extraer_asignacion(nodo) {
            if let Some(e) = expr_opt {
                let v = self.gen_atom(e);
                self.code.push(format!("{} = {}", var, v));
            }
            return;
        }
        if let Some((var, op)) = extraer_inc_dec(nodo) {
            let t = self.new_temp();
            self.code.push(format!("{} = {} {} 1", t, var, op));
            self.code.push(format!("{} = {}", var, t));
            return;
        }
        if let Some(dests) = extraer_destinos_entrada(nodo) {
            for d in dests {
                self.code.push(format!("READ {}", d));
            }
            return;
        }
        if name == "Salida (cout)" {
            if let Some(ch) = &nodo.children {
                for e in ch {
                    let v = self.gen_atom(e);
                    self.code.push(format!("WRITE {}", v));
                }
            }
            return;
        }
        if name == "Sentencia IF" {
            let l_true = self.new_label();
            let l_false = self.new_label();
            let l_end = self.new_label();
            let mut has_else = false;
            if let Some(ch) = &nodo.children {
                for c in ch {
                    if c.name == "Condición" {
                        if let Some(gc) = &c.children {
                            if let Some(e) = gc.first() { self.gen_bool(e, &l_true, &l_false); }
                        }
                        self.code.push(format!("{}:", l_true));
                    } else if c.name == "Bloque THEN" {
                        if let Some(gc) = &c.children { for s in gc { self.generar(s); } }
                    } else if c.name == "Bloque ELSE" {
                        has_else = true;
                        self.code.push(format!("goto {}", l_end));
                        self.code.push(format!("{}:", l_false));
                        if let Some(gc) = &c.children { for s in gc { self.generar(s); } }
                    }
                }
            }
            if has_else {
                self.code.push(format!("{}:", l_end));
            } else {
                self.code.push(format!("{}:", l_false));
            }
            return;
        }
        if name == "Bucle WHILE" {
            let l_start = self.new_label();
            let l_true = self.new_label();
            let l_false = self.new_label();
            self.code.push(format!("{}:", l_start));
            if let Some(ch) = &nodo.children {
                for c in ch {
                    if c.name == "Condición" {
                        if let Some(gc) = &c.children {
                            if let Some(e) = gc.first() { self.gen_bool(e, &l_true, &l_false); }
                        }
                        self.code.push(format!("{}:", l_true));
                    } else if c.name == "Cuerpo" {
                        if let Some(gc) = &c.children { for s in gc { self.generar(s); } }
                    }
                }
            }
            self.code.push(format!("goto {}", l_start));
            self.code.push(format!("{}:", l_false));
            return;
        }
        if name.starts_with("Bucle DO-") {
            let es_until = name.contains("UNTIL");
            let l_start = self.new_label();
            let l_end = self.new_label();
            self.code.push(format!("{}:", l_start));
            if let Some(ch) = &nodo.children {
                for c in ch {
                    if c.name == "Cuerpo" {
                        if let Some(gc) = &c.children { for s in gc { self.generar(s); } }
                    } else if c.name == "Condición" {
                        if let Some(gc) = &c.children {
                            if let Some(e) = gc.first() {
                                if es_until {
                                    self.gen_bool(e, &l_end, &l_start);
                                } else {
                                    self.gen_bool(e, &l_start, &l_end);
                                }
                            }
                        }
                    }
                }
            }
            self.code.push(format!("{}:", l_end));
            return;
        }
        if let Some(ch) = &nodo.children {
            for c in ch { self.generar(c); }
        }
    }
}

struct BackpatchGen {
    instrucciones: Vec<String>,
    eventos: Vec<String>,
    temp_counter: usize,
}

impl BackpatchGen {
    fn new() -> Self {
        Self { instrucciones: Vec::new(), eventos: Vec::new(), temp_counter: 1 }
    }
    fn nextinstr(&self) -> usize {
        self.instrucciones.len()
    }
    fn emit(&mut self, s: &str) {
        self.instrucciones.push(s.to_string());
    }
    fn backpatch(&mut self, lista: &[usize], destino: usize) {
        if lista.is_empty() { return; }
        for &idx in lista {
            if let Some(inst) = self.instrucciones.get_mut(idx) {
                *inst = inst.replace("__", &destino.to_string());
            }
        }
        let items = lista.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(", ");
        self.eventos.push(format!("backpatch([{}], {})", items, destino));
    }
    fn gen_expr(&mut self, nodo: &AstNode) -> String {
        let name = &nodo.name;
        if name.starts_with("Número: ") { return name.replacen("Número: ", "", 1).trim().to_string(); }
        if name.starts_with("Booleano: ") { return name.replacen("Booleano: ", "", 1).trim().to_string(); }
        if name.starts_with("Identificador: ") { return name.replacen("Identificador: ", "", 1).trim().to_string(); }
        if name.starts_with("Cadena: ") { return name.replacen("Cadena: ", "", 1).trim().to_string(); }
        if name.starts_with("Símbolo: ") { return name.replacen("Símbolo: ", "", 1).trim().to_string(); }
        if name.starts_with("Agrupación") {
            if let Some(ch) = &nodo.children {
                if let Some(f) = ch.first() { return self.gen_expr(f); }
            }
        }
        if name.starts_with("Op Unaria") {
            if let Some(ch) = &nodo.children {
                if let Some(f) = ch.first() {
                    let s = self.gen_expr(f);
                    let t = format!("t{}", self.temp_counter);
                    self.temp_counter += 1;
                    let op = if name.contains('!') { "!" } else { "-" };
                    self.emit(&format!("{} = {}{}", t, op, s));
                    return t;
                }
            }
        }
        if let Some(ch) = &nodo.children {
            let mut l = String::new();
            let mut r = String::new();
            for c in ch {
                if c.name == "Izq" || c.name == "Base" {
                    if let Some(gc) = &c.children { if let Some(s) = gc.first() { l = self.gen_expr(s); } }
                } else if c.name == "Der" || c.name == "Exponente" {
                    if let Some(gc) = &c.children { if let Some(s) = gc.first() { r = self.gen_expr(s); } }
                }
            }
            let op_found = extraer_op_binario(name);
            let op = if op_found.is_empty() { "+" } else { op_found };
            let t = format!("t{}", self.temp_counter);
            self.temp_counter += 1;
            self.emit(&format!("{} = {} {} {}", t, l, op, r));
            return t;
        }
        "0".to_string()
    }
    fn gen_bool(&mut self, nodo: &AstNode) -> (Vec<usize>, Vec<usize>) {
        if nodo.name.starts_with("Agrupación") {
            if let Some(ch) = &nodo.children {
                if let Some(f) = ch.first() { return self.gen_bool(f); }
            }
        }
        if nodo.name.starts_with("Op Unaria") && nodo.name.contains('!') {
            if let Some(ch) = &nodo.children {
                if let Some(f) = ch.first() {
                    let (t, fl) = self.gen_bool(f);
                    return (fl, t);
                }
            }
        }
        if nodo.name.contains("&&") {
            let mut b1_t = vec![];
            let mut b1_f = vec![];
            let mut b2_t = vec![];
            let mut b2_f = vec![];
            if let Some(ch) = &nodo.children {
                for c in ch {
                    if c.name == "Izq" {
                        if let Some(gc) = &c.children {
                            if let Some(s) = gc.first() { (b1_t, b1_f) = self.gen_bool(s); }
                        }
                    }
                }
                let m = self.nextinstr();
                self.backpatch(&b1_t, m);
                for c in ch {
                    if c.name == "Der" {
                        if let Some(gc) = &c.children {
                            if let Some(s) = gc.first() { (b2_t, b2_f) = self.gen_bool(s); }
                        }
                    }
                }
            }
            b1_f.extend(b2_f);
            return (b2_t, b1_f);
        }
        if nodo.name.contains("||") {
            let mut b1_t = vec![];
            let mut b1_f = vec![];
            let mut b2_t = vec![];
            let mut b2_f = vec![];
            if let Some(ch) = &nodo.children {
                for c in ch {
                    if c.name == "Izq" {
                        if let Some(gc) = &c.children {
                            if let Some(s) = gc.first() { (b1_t, b1_f) = self.gen_bool(s); }
                        }
                    }
                }
                let m = self.nextinstr();
                self.backpatch(&b1_f, m);
                for c in ch {
                    if c.name == "Der" {
                        if let Some(gc) = &c.children {
                            if let Some(s) = gc.first() { (b2_t, b2_f) = self.gen_bool(s); }
                        }
                    }
                }
            }
            b1_t.extend(b2_t);
            return (b1_t, b2_f);
        }
        if nodo.name.starts_with("Operación Relacional:") {
            let mut l = String::new();
            let mut r = String::new();
            if let Some(ch) = &nodo.children {
                for c in ch {
                    if c.name == "Izq" {
                        if let Some(gc) = &c.children { if let Some(s) = gc.first() { l = self.gen_expr(s); } }
                    } else if c.name == "Der" {
                        if let Some(gc) = &c.children { if let Some(s) = gc.first() { r = self.gen_expr(s); } }
                    }
                }
            }
            let op = nodo.name.split(':').nth(1).unwrap_or("==").trim();
            let i_true = self.nextinstr();
            self.emit(&format!("if {} {} {} goto __", l, op, r));
            let i_false = self.nextinstr();
            self.emit("goto __");
            self.eventos.push(format!("truelist = makelist({}), falselist = makelist({})", i_true, i_false));
            return (vec![i_true], vec![i_false]);
        }
        let v = self.gen_expr(nodo);
        let i_true = self.nextinstr();
        self.emit(&format!("if {} != 0 goto __", v));
        let i_false = self.nextinstr();
        self.emit("goto __");
        self.eventos.push(format!("truelist = makelist({}), falselist = makelist({})", i_true, i_false));
        (vec![i_true], vec![i_false])
    }
    fn generar(&mut self, nodo: &AstNode) -> Vec<usize> {
        let name = &nodo.name;
        if let Some((var, expr_opt)) = extraer_asignacion(nodo) {
            if let Some(e) = expr_opt {
                let v = self.gen_expr(e);
                self.emit(&format!("{} = {}", var, v));
            }
            return vec![];
        }
        if let Some((var, op)) = extraer_inc_dec(nodo) {
            let t = format!("t{}", self.temp_counter);
            self.temp_counter += 1;
            self.emit(&format!("{} = {} {} 1", t, var, op));
            self.emit(&format!("{} = {}", var, t));
            return vec![];
        }
        if let Some(dests) = extraer_destinos_entrada(nodo) {
            for d in dests {
                self.emit(&format!("read {}", d));
            }
            return vec![];
        }
        if name == "Salida (cout)" {
            if let Some(ch) = &nodo.children {
                for e in ch {
                    let v = self.gen_expr(e);
                    self.emit(&format!("write {}", v));
                }
            }
            return vec![];
        }
        if name == "Sentencia IF" {
            let mut truelist = vec![];
            let mut falselist = vec![];
            let mut nextlist = vec![];
            let mut has_else = false;
            if let Some(ch) = &nodo.children {
                for c in ch {
                    if c.name == "Condición" {
                        if let Some(gc) = &c.children {
                            if let Some(e) = gc.first() {
                                let (t, f) = self.gen_bool(e);
                                truelist = t;
                                falselist = f;
                            }
                        }
                        let m1 = self.nextinstr();
                        self.backpatch(&truelist, m1);
                    } else if c.name == "Bloque THEN" {
                        if let Some(gc) = &c.children {
                            for s in gc {
                                let n = self.generar(s);
                                nextlist.extend(n);
                            }
                        }
                    } else if c.name == "Bloque ELSE" {
                        has_else = true;
                        let n_jump = self.nextinstr();
                        self.emit("goto __");
                        nextlist.push(n_jump);
                        let m2 = self.nextinstr();
                        self.backpatch(&falselist, m2);
                        if let Some(gc) = &c.children {
                            for s in gc {
                                let n = self.generar(s);
                                nextlist.extend(n);
                            }
                        }
                    }
                }
            }
            if !has_else {
                nextlist.extend(falselist);
            }
            let m_end = self.nextinstr();
            self.backpatch(&nextlist, m_end);
            return vec![];
        }
        if name == "Bucle WHILE" {
            let m1 = self.nextinstr();
            let mut truelist = vec![];
            let mut falselist = vec![];
            if let Some(ch) = &nodo.children {
                for c in ch {
                    if c.name == "Condición" {
                        if let Some(gc) = &c.children {
                            if let Some(e) = gc.first() {
                                let (t, f) = self.gen_bool(e);
                                truelist = t;
                                falselist = f;
                            }
                        }
                        let m2 = self.nextinstr();
                        self.backpatch(&truelist, m2);
                    } else if c.name == "Cuerpo" {
                        if let Some(gc) = &c.children {
                            for s in gc { let _ = self.generar(s); }
                        }
                    }
                }
            }
            self.emit(&format!("goto {}", m1));
            let m_end = self.nextinstr();
            self.backpatch(&falselist, m_end);
            return vec![];
        }
        if name.starts_with("Bucle DO-") {
            let es_until = name.contains("UNTIL");
            let m1 = self.nextinstr();
            if let Some(ch) = &nodo.children {
                for c in ch {
                    if c.name == "Cuerpo" {
                        if let Some(gc) = &c.children {
                            for s in gc { let _ = self.generar(s); }
                        }
                    } else if c.name == "Condición" {
                        if let Some(gc) = &c.children {
                            if let Some(e) = gc.first() {
                                let (t, f) = self.gen_bool(e);
                                let m_end = self.nextinstr();
                                if es_until {
                                    self.backpatch(&f, m1);
                                    self.backpatch(&t, m_end);
                                } else {
                                    self.backpatch(&t, m1);
                                    self.backpatch(&f, m_end);
                                }
                            }
                        }
                    }
                }
            }
            return vec![];
        }
        if let Some(ch) = &nodo.children {
            for c in ch {
                let _ = self.generar(c);
            }
        }
        vec![]
    }
    fn finalizar(self, _end: usize) -> BackpatchReport {
        let instrucciones = self
            .instrucciones
            .into_iter()
            .enumerate()
            .map(|(i, inst)| format!("{:02}: {}", i, inst))
            .collect();
        BackpatchReport {
            instrucciones,
            eventos: self.eventos,
        }
    }
}
