use serde::{Serialize, Deserialize};
use crate::lexer::Token;
use crate::lang::Lenguaje;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AstNode {
    pub name: String,
    pub linea: usize,
    pub children: Option<Vec<AstNode>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ParserError {
    pub linea: usize,
    pub col: usize,
    pub tipo: String,
    pub lexema: String,
    pub msg: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ParserResult {
    pub success: bool,
    pub tree: Option<AstNode>,
    pub errores: Vec<ParserError>,
}

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    total: usize,
    errores: Vec<ParserError>,
    panic_mode: bool,
}

struct TipoIdInfo {
    valor: String,
    linea: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        let filtered: Vec<Token> = tokens
            .into_iter()
            .filter(|t| t.tipo != "COM_MULTI" && t.tipo != "COM_SIMPLE")
            .collect();
        let total = filtered.len();
        Self {
            tokens: filtered,
            pos: 0,
            total,
            errores: Vec::new(),
            panic_mode: false,
        }
    }

    fn current(&self) -> Token {
        if self.pos < self.total {
            let t = &self.tokens[self.pos];
            Token {
                linea: t.linea,
                col: t.col,
                tipo: t.tipo.clone(),
                lexema: t.lexema.clone(),
            }
        } else if self.total > 0 {
            let t = &self.tokens[self.total - 1];
            Token {
                linea: t.linea,
                col: t.col,
                tipo: "EOF".to_string(),
                lexema: "EOF".to_string(),
            }
        } else {
            Token {
                linea: 1,
                col: 1,
                tipo: "EOF".to_string(),
                lexema: "EOF".to_string(),
            }
        }
    }

    fn advance(&mut self) {
        if self.pos < self.total.saturating_sub(1) {
            self.pos += 1;
        }
    }

    fn match_lexema(&mut self, esperado: &str) -> bool {
        let t = self.current();
        if t.lexema == esperado {
            self.advance();
            true
        } else {
            self.error(&format!(
                "Se esperaba '{}' pero se encontró '{}'",
                esperado, t.lexema
            ));
            false
        }
    }

    fn error(&mut self, msg: &str) {
        if self.panic_mode {
            return;
        }
        self.panic_mode = true;
        let t = self.current();
        self.errores.push(ParserError {
            linea: t.linea,
            col: t.col,
            tipo: "ERROR_SINTÁCTICO".to_string(),
            lexema: t.lexema,
            msg: msg.to_string(),
        });
    }

    fn synchronize(&mut self) {
        self.panic_mode = false;
        while self.current().tipo != "EOF" {
            if self.current().lexema == ";" {
                self.advance();
                return;
            }
            match self.current().lexema.as_str() {
                "int" | "float" | "double" | "bool" | "real" | "if" | "while" | "do" | "for" | "switch"
                | "case" | "default" | "cin" | "cout" | "}" | "end" | "else" | "then" => return,
                _ => self.advance(),
            }
        }
    }

    pub fn parse(&mut self) -> ParserResult {
        self.parse_con_lenguaje(Lenguaje::C)
    }

    pub fn parse_con_lenguaje(&mut self, lang: Lenguaje) -> ParserResult {
        if self.total == 0 {
            return ParserResult {
                success: true,
                tree: None,
                errores: vec![],
            };
        }
        let ast = match lang {
            Lenguaje::C => self.programa(),
            Lenguaje::Tiny => self.programa_tiny(),
            Lenguaje::Python => self.programa_python(),
            Lenguaje::Ruby => self.programa_ruby(),
            Lenguaje::Html => self.programa_html(),
        };
        if lang == Lenguaje::C && self.current().tipo != "EOF" {
            self.error("Código inesperado al final del archivo.");
        }
        ParserResult {
            success: self.errores.is_empty(),
            tree: Some(ast),
            errores: self.errores.clone(),
        }
    }

    fn programa(&mut self) -> AstNode {
        let t_main = self.current();

        // Soportar tanto `main {` (Indómito) como `int main() {` / `void main() {` (C estándar)
        if (t_main.lexema == "int" || t_main.lexema == "void")
            && self.pos + 1 < self.total
            && self.tokens[self.pos + 1].lexema == "main"
        {
            self.advance(); // int/void
            self.advance(); // main
            if self.current().lexema == "(" {
                self.advance();
                while self.current().tipo != "EOF" && self.current().lexema != ")" {
                    self.advance();
                }
                if self.current().lexema == ")" {
                    self.advance();
                }
            }
        } else if !self.match_lexema("main") {
            self.error("El programa debe iniciar con 'main'");
            self.synchronize();
        }

        if !self.match_lexema("{") {
            while self.current().tipo != "EOF" {
                if self.current().lexema == "{" && self.current().col == 1 {
                    break;
                }
                self.advance();
            }
            if self.current().lexema == "{" {
                self.advance();
            } else {
                self.error("Se esperaba '{' después de main");
            }
        }

        let nodos = self.lista_declaracion();

        if self.current().lexema == "}" {
            self.advance();
        } else {
            self.error("Se esperaba '}' al final del programa");
        }

        AstNode {
            name: "Programa Principal".to_string(),
            linea: t_main.linea,
            children: Some(nodos),
        }
    }

    fn lista_declaracion(&mut self) -> Vec<AstNode> {
        let mut nodos = Vec::new();
        while self.current().tipo != "EOF" && self.current().lexema != "}" {
            let t = self.current();
            if matches!(t.lexema.as_str(), "int" | "float" | "double" | "bool" | "real") {
                let decl_nodes = self.declaracion_variable_con_init();
                nodos.extend(decl_nodes);
            } else if let Some(nodo) = self.sentencia() {
                nodos.push(nodo);
            }
            if self.panic_mode {
                self.synchronize();
            }
        }
        nodos
    }

    fn declaracion_variable_con_init(&mut self) -> Vec<AstNode> {
        let t = self.current();
        let tipo = self.tipo();
        let mut ids: Vec<TipoIdInfo> = Vec::new();
        let mut inits: Vec<(TipoIdInfo, AstNode)> = Vec::new();

        let t_id = self.current();
        if t_id.tipo == "ID" {
            let first_info = TipoIdInfo {
                valor: t_id.lexema.clone(),
                linea: t_id.linea,
            };
            self.advance();
            if self.current().lexema == "=" {
                self.advance();
                if let Some(expr) = self.expresion() {
                    inits.push((
                        TipoIdInfo {
                            valor: first_info.valor.clone(),
                            linea: first_info.linea,
                        },
                        expr,
                    ));
                }
            }
            ids.push(first_info);

            while self.current().lexema == "," {
                self.advance();
                let t2 = self.current();
                if t2.tipo == "ID" {
                    let next_info = TipoIdInfo {
                        valor: t2.lexema.clone(),
                        linea: t2.linea,
                    };
                    self.advance();
                    if self.current().lexema == "=" {
                        self.advance();
                        if let Some(expr) = self.expresion() {
                            inits.push((
                                TipoIdInfo {
                                    valor: next_info.valor.clone(),
                                    linea: next_info.linea,
                                },
                                expr,
                            ));
                        }
                    }
                    ids.push(next_info);
                } else {
                    self.error("Se esperaba un identificador después de ','");
                    break;
                }
            }
        } else {
            self.error("Se esperaba un identificador");
        }

        let mut resultado = Vec::new();
        if let Some(tp) = tipo {
            if !ids.is_empty() {
                let mut nodos = Vec::new();
                nodos.push(AstNode {
                    name: format!("Tipo: {}", tp.valor),
                    linea: tp.linea,
                    children: None,
                });
                for id in ids {
                    nodos.push(AstNode {
                        name: format!("ID: {}", id.valor),
                        linea: id.linea,
                        children: None,
                    });
                }
                if !self.match_lexema(";") {
                    self.synchronize();
                }
                resultado.push(AstNode {
                    name: "Declaración Variable".to_string(),
                    linea: t.linea,
                    children: Some(nodos),
                });
                for (id_info, expr) in inits {
                    resultado.push(AstNode {
                        name: "Asignación (=)".to_string(),
                        linea: id_info.linea,
                        children: Some(vec![
                            AstNode {
                                name: format!("Variable: {}", id_info.valor),
                                linea: id_info.linea,
                                children: None,
                            },
                            AstNode {
                                name: "Valor".to_string(),
                                linea: id_info.linea,
                                children: Some(vec![expr]),
                            },
                        ]),
                    });
                }
            }
        }
        resultado
    }

    fn tipo(&mut self) -> Option<TipoIdInfo> {
        let t = self.current();
        match t.lexema.as_str() {
            "int" | "float" | "double" | "bool" | "real" => {
                self.advance();
                Some(TipoIdInfo {
                    valor: t.lexema,
                    linea: t.linea,
                })
            }
            _ => {
                self.error("Se esperaba un tipo de dato");
                None
            }
        }
    }

    fn is_do_while_terminator(&mut self) -> bool {
        if self.current().lexema == "until" {
            return true;
        }
        if self.current().lexema != "while" {
            return false;
        }
        let mut pos_aux = self.pos;
        let mut found_until = false;
        let mut brace_depth = 0;
        while pos_aux < self.total {
            let tok = &self.tokens[pos_aux];
            if tok.lexema == "{" {
                brace_depth += 1;
            } else if tok.lexema == "}" {
                brace_depth -= 1;
            }
            if brace_depth <= 0 && tok.lexema == "until" {
                found_until = true;
                break;
            }
            if tok.lexema == "main" || tok.tipo == "EOF" {
                break;
            }
            pos_aux += 1;
        }
        if found_until {
            return false;
        }

        let saved = self.pos;
        self.advance();
        self.expresion();
        let next = self.current().lexema.clone();
        self.pos = saved;
        next != "{"
    }

    fn lista_sentencias_do_cuerpo(&mut self) -> Vec<AstNode> {
        let mut nodos = Vec::new();
        while self.current().tipo != "EOF" && self.current().lexema != "}" && self.current().lexema != "until" {
            if self.is_do_while_terminator() {
                break;
            }
            if let Some(nodo) = self.sentencia() {
                nodos.push(nodo);
            }
            if self.panic_mode {
                self.synchronize();
            }
        }
        nodos
    }

    fn lista_sentencias(&mut self, extra_stops: &[&str]) -> Vec<AstNode> {
        let mut nodos = Vec::new();
        let mut stops = vec!["end", "else", "}"];
        stops.extend_from_slice(extra_stops);

        while self.current().tipo != "EOF" && !stops.contains(&self.current().lexema.as_str()) {
            if let Some(nodo) = self.sentencia() {
                nodos.push(nodo);
            }
            if self.panic_mode {
                self.synchronize();
            }
        }
        nodos
    }

    fn sentencia(&mut self) -> Option<AstNode> {
        let t = self.current();
        if t.lexema == ";" {
            self.advance();
            return None;
        }

        if t.lexema == "{" {
            self.advance();
            let nodos = self.lista_sentencias(&[]);
            if !self.match_lexema("}") {
                self.synchronize();
            }
            return Some(AstNode {
                name: "Llaves".to_string(),
                linea: t.linea,
                children: Some(nodos),
            });
        }

        match t.lexema.as_str() {
            "if" => return Some(self.seleccion()),
            "while" => return Some(self.iteracion()),
            "do" => return Some(self.repeticion()),
            "for" => return Some(self.sent_for_c()),
            "switch" => return Some(self.sent_switch_c()),
            "cin" => return Some(self.sent_in()),
            "cout" => return Some(self.sent_in_out("cout")),
            "printf" => return Some(self.sent_printf()),
            "scanf" => return Some(self.sent_scanf()),
            "return" => return Some(self.sent_return()),
            "int" | "float" | "double" | "bool" | "real" | "char" => {
                self.error("Declaración de variable no permitida en este ámbito");
                self.panic_mode = false;
                let _ = self.declaracion_variable_con_init();
                return None;
            }
            _ => {
                if t.tipo == "ID" {
                    return Some(self.asignacion());
                } else if ["+", "-", "*", "/"].contains(&t.lexema.as_str()) {
                    self.error(&format!("Expresión incompleta. Se encontró '{}'", t.lexema));
                    self.panic_mode = false;
                    self.advance();
                    if self.current().lexema == ";" {
                        self.advance();
                    }
                    return Some(AstNode {
                        name: format!("Expresión incompleta: {}", t.lexema),
                        linea: t.linea,
                        children: None,
                    });
                } else {
                    self.error(&format!("Sentencia inválida. Se encontró '{}'", t.lexema));
                    self.advance();
                    return Some(AstNode {
                        name: format!("Sentencia inválida: {}", t.lexema),
                        linea: t.linea,
                        children: None,
                    });
                }
            }
        }
    }

    fn asignacion(&mut self) -> AstNode {
        let t = self.current();
        self.advance(); // Consumir ID

        let mut is_inc = false;
        let mut is_dec = false;

        // Validar ++ / -- ya sea en un token o en dos separados por culpa del Lexer
        if self.current().lexema == "++" {
            is_inc = true;
            self.advance();
        } else if self.current().lexema == "--" {
            is_dec = true;
            self.advance();
        } else if self.current().lexema == "+" {
            self.advance();
            if self.current().lexema == "+" {
                is_inc = true;
                self.advance();
            } else {
                self.pos -= 1; // Backtrack si solo era un + (ej. asignacion incompleta)
            }
        } else if self.current().lexema == "-" {
            self.advance();
            if self.current().lexema == "-" {
                is_dec = true;
                self.advance();
            } else {
                self.pos -= 1; // Backtrack
            }
        }

        if is_inc || is_dec {
            if !self.match_lexema(";") {
                self.synchronize();
            }
            let name = if is_inc {
                "Incremento (++)".to_string()
            } else {
                "Decremento (--)".to_string()
            };
            return AstNode {
                name,
                linea: t.linea,
                children: Some(vec![AstNode {
                    name: format!("Variable: {}", t.lexema),
                    linea: t.linea,
                    children: None,
                }]),
            };
        }

        if matches!(self.current().lexema.as_str(), "+=" | "-=" | "*=" | "/=") {
            let op_lex = self.current().lexema.clone();
            let op_char = &op_lex[0..1];
            self.advance();
            let exp = self.sent_expresion();
            let op_name = if op_char == "+" || op_char == "-" {
                format!("Operación Aditiva ({})", op_char)
            } else {
                format!("Operación Multiplicativa ({})", op_char)
            };
            let desugared = AstNode {
                name: op_name,
                linea: t.linea,
                children: Some(vec![
                    AstNode {
                        name: "Izq".to_string(),
                        linea: t.linea,
                        children: Some(vec![AstNode {
                            name: format!("Identificador: {}", t.lexema),
                            linea: t.linea,
                            children: None,
                        }]),
                    },
                    AstNode {
                        name: "Der".to_string(),
                        linea: t.linea,
                        children: Some(exp.into_iter().collect()),
                    },
                ]),
            };
            return AstNode {
                name: "Asignación (=)".to_string(),
                linea: t.linea,
                children: Some(vec![
                    AstNode {
                        name: format!("Variable: {}", t.lexema),
                        linea: t.linea,
                        children: None,
                    },
                    AstNode {
                        name: "Valor".to_string(),
                        linea: t.linea,
                        children: Some(vec![desugared]),
                    },
                ]),
            };
        }

        if self.match_lexema("=") {
            let exp = self.sent_expresion();
            let mut children = vec![AstNode {
                name: format!("Variable: {}", t.lexema),
                linea: t.linea,
                children: None,
            }];
            let exp_nodes = if let Some(e) = exp { vec![e] } else { vec![] };
            children.push(AstNode {
                name: "Valor".to_string(),
                linea: t.linea,
                children: Some(exp_nodes),
            });
            return AstNode {
                name: "Asignación (=)".to_string(),
                linea: t.linea,
                children: Some(children),
            };
        }

        if ["+", "-", "*", "/"].contains(&self.current().lexema.as_str()) {
            let op = self.current().lexema.clone();
            self.advance();
            self.error(&format!("Expresión incompleta tras '{}{}'", t.lexema, op));
            self.panic_mode = false;
            if self.current().lexema == ";" {
                self.advance();
            }
            return AstNode {
                name: format!("Expresión incompleta: {}{}", t.lexema, op),
                linea: t.linea,
                children: Some(vec![AstNode {
                    name: format!("Variable: {}", t.lexema),
                    linea: t.linea,
                    children: None,
                }]),
            };
        }

        self.error(&format!(
            "Se esperaba '=' o '++' o '--' pero se encontró '{}'",
            self.current().lexema
        ));
        self.panic_mode = false;
        self.synchronize();
        AstNode {
            name: format!("Asignación inválida: {}", t.lexema),
            linea: t.linea,
            children: None,
        }
    }

    fn sent_expresion(&mut self) -> Option<AstNode> {
        if self.current().lexema == ";" {
            self.advance();
            return None;
        }
        let exp = self.expresion();
        if !self.match_lexema(";") {
            self.synchronize();
        }
        exp
    }

    fn seleccion(&mut self) -> AstNode {
        let t = self.current();
        self.advance();
        let exp = self.expresion();

        let usa_llaves = self.current().lexema == "{";
        let cuerpo_then;
        let mut cuerpo_else = Vec::new();

        if usa_llaves {
            self.advance();
            cuerpo_then = self.lista_sentencias(&[]);
            if !self.match_lexema("}") {
                self.synchronize();
            }
            if self.current().lexema == "else" {
                self.advance();
                if self.current().lexema == "{" {
                    self.advance();
                    cuerpo_else = self.lista_sentencias(&[]);
                    if !self.match_lexema("}") {
                        self.synchronize();
                    }
                } else if self.current().lexema == "if" {
                    cuerpo_else = vec![self.seleccion()];
                } else {
                    cuerpo_else = self.lista_sentencias(&["end"]);
                    if self.current().lexema == "end" {
                        self.advance();
                    }
                }
            }
        } else {
            if !self.match_lexema("then") {
                self.panic_mode = false;
            }
            cuerpo_then = self.lista_sentencias(&["else", "end"]);
            if self.current().lexema == "else" {
                self.advance();
                if self.current().lexema == "{" {
                    self.advance();
                    cuerpo_else = self.lista_sentencias(&[]);
                    if !self.match_lexema("}") {
                        self.synchronize();
                    }
                } else {
                    cuerpo_else = self.lista_sentencias(&["end"]);
                    if !self.match_lexema("end") {
                        self.synchronize();
                    }
                }
            } else if !self.match_lexema("end") {
                self.synchronize();
            }
        }

        let mut children = vec![
            AstNode {
                name: "Condición".to_string(),
                linea: t.linea,
                children: Some(if let Some(e) = exp { vec![e] } else { vec![] }),
            },
            AstNode {
                name: "Bloque THEN".to_string(),
                linea: t.linea,
                children: Some(cuerpo_then),
            },
        ];
        if !cuerpo_else.is_empty() {
            children.push(AstNode {
                name: "Bloque ELSE".to_string(),
                linea: t.linea,
                children: Some(cuerpo_else),
            });
        }

        AstNode {
            name: "Sentencia IF".to_string(),
            linea: t.linea,
            children: Some(children),
        }
    }

    fn iteracion(&mut self) -> AstNode {
        let t = self.current();
        self.advance();
        let exp = self.expresion();

        let mut has_brace = false;
        let cuerpo = if self.current().lexema == "{" {
            self.advance();
            has_brace = true;
            self.lista_sentencias(&[])
        } else {
            self.lista_sentencias(&["end"])
        };

        if has_brace {
            if !self.match_lexema("}") {
                self.synchronize();
            }
        } else {
            if self.current().lexema == "end" {
                self.advance();
            } else if self.current().lexema == "}" {
                self.advance();
            }
        }

        AstNode {
            name: "Bucle WHILE".to_string(),
            linea: t.linea,
            children: Some(vec![
                AstNode {
                    name: "Condición".to_string(),
                    linea: t.linea,
                    children: Some(if let Some(e) = exp { vec![e] } else { vec![] }),
                },
                AstNode {
                    name: "Cuerpo".to_string(),
                    linea: t.linea,
                    children: Some(cuerpo),
                },
            ]),
        }
    }

    fn repeticion(&mut self) -> AstNode {
        let t = self.current();
        self.advance();

        let mut has_brace = false;
        if self.current().lexema == "{" {
            self.advance();
            has_brace = true;
        }
        let cuerpo = self.lista_sentencias_do_cuerpo();

        if has_brace {
            if self.current().lexema == "}" {
                self.advance();
            } else {
                self.error("Se esperaba '}' antes de until o while");
            }
        } else {
            if self.current().lexema == "}" {
                self.advance();
            }
        }

        let t_term = self.current();
        let mut exp = None;
        let mut linea_condicion = t.linea;
        let mut nombre_bucle = "Bucle DO-WHILE".to_string();

        if self.current().lexema == "until" || self.current().lexema == "while" {
            if self.current().lexema == "until" {
                nombre_bucle = "Bucle DO-UNTIL".to_string();
            }
            self.advance();
            exp = self.expresion();
            linea_condicion = t_term.linea;
        } else {
            self.error("Se esperaba 'until' o 'while' al final del do");
            self.synchronize();
        }

        AstNode {
            name: nombre_bucle,
            linea: t.linea,
            children: Some(vec![
                AstNode {
                    name: "Cuerpo".to_string(),
                    linea: t.linea,
                    children: Some(cuerpo),
                },
                AstNode {
                    name: "Condición".to_string(),
                    linea: linea_condicion,
                    children: Some(if let Some(e) = exp { vec![e] } else { vec![] }),
                },
            ]),
        }
    }

    fn sent_in(&mut self) -> AstNode {
        let t = self.current();
        self.advance();
        let mut nodos = Vec::new();

        if self.current().lexema == ">>" {
            while self.current().lexema == ">>" {
                self.advance();
                let t2 = self.current();
                if t2.tipo == "ID" {
                    nodos.push(AstNode {
                        name: format!("Destino: {}", t2.lexema),
                        linea: t2.linea,
                        children: None,
                    });
                    self.advance();
                } else if !self.panic_mode {
                    self.error("Se esperaba un identificador");
                    break;
                }
            }
        } else {
            self.error("Se esperaba '>>' despues de cin");
            self.panic_mode = false;
            let t2 = self.current();
            if t2.tipo == "ID" {
                nodos.push(AstNode {
                    name: format!("Destino: {}", t2.lexema),
                    linea: t2.linea,
                    children: None,
                });
                self.advance();
            }
        }

        if !self.match_lexema(";") {
            self.synchronize();
        }

        AstNode {
            name: "Entrada (cin)".to_string(),
            linea: t.linea,
            children: Some(nodos),
        }
    }

    fn sent_in_out(&mut self, _type: &str) -> AstNode {
        let t = self.current();
        self.advance();
        let mut nodos = Vec::new();

        if self.match_lexema("<<") {
            if let Some(s) = self.salida() {
                nodos.push(s);
            }
            while self.current().lexema == "<<" {
                self.advance();
                if let Some(s) = self.salida() {
                    nodos.push(s);
                }
            }
        } else if ["ID", "CADENA", "NUM_ENTERO", "NUM_REAL"].contains(&self.current().tipo.as_str())
        {
            self.error("Se esperaba '<<' despues de cout");
            self.panic_mode = false;
            if let Some(s) = self.salida() {
                nodos.push(s);
            }
        } else {
            self.error("Se esperaba '<<' despues de cout");
            self.synchronize();
        }

        if self.current().lexema == ";" {
            self.advance();
        }

        AstNode {
            name: "Salida (cout)".to_string(),
            linea: t.linea,
            children: Some(nodos),
        }
    }

    fn salida(&mut self) -> Option<AstNode> {
        let t = self.current();
        if t.tipo == "CADENA" {
            self.advance();
            Some(AstNode {
                name: format!("Cadena: {}", t.lexema),
                linea: t.linea,
                children: None,
            })
        } else {
            self.expresion()
        }
    }

    fn expresion(&mut self) -> Option<AstNode> {
        self.exp_or()
    }

    fn exp_or(&mut self) -> Option<AstNode> {
        let mut nodo = self.exp_and();
        while self.current().lexema == "||" {
            let t = self.current();
            self.advance();
            let der = self.exp_and();
            nodo = Some(AstNode {
                name: "Op Lógico (||)".to_string(),
                linea: t.linea,
                children: Some(vec![
                    AstNode {
                        name: "Izq".to_string(),
                        linea: t.linea,
                        children: Some(if let Some(n) = nodo { vec![n] } else { vec![] }),
                    },
                    AstNode {
                        name: "Der".to_string(),
                        linea: t.linea,
                        children: Some(if let Some(d) = der { vec![d] } else { vec![] }),
                    },
                ]),
            });
        }
        nodo
    }

    fn exp_and(&mut self) -> Option<AstNode> {
        let mut nodo = self.exp_relacional();
        while self.current().lexema == "&&" {
            let t = self.current();
            self.advance();
            let der = self.exp_relacional();
            nodo = Some(AstNode {
                name: "Op Lógico (&&)".to_string(),
                linea: t.linea,
                children: Some(vec![
                    AstNode {
                        name: "Izq".to_string(),
                        linea: t.linea,
                        children: Some(if let Some(n) = nodo { vec![n] } else { vec![] }),
                    },
                    AstNode {
                        name: "Der".to_string(),
                        linea: t.linea,
                        children: Some(if let Some(d) = der { vec![d] } else { vec![] }),
                    },
                ]),
            });
        }
        nodo
    }

    fn exp_relacional(&mut self) -> Option<AstNode> {
        let nodo = self.expresion_simple();
        if ["<", "<=", ">", ">=", "==", "!="].contains(&self.current().lexema.as_str()) {
            let t = self.current();
            self.advance();
            let der = self.expresion_simple();
            return Some(AstNode {
                name: format!("Operación Relacional ({})", t.lexema),
                linea: t.linea,
                children: Some(vec![
                    AstNode {
                        name: "Izq".to_string(),
                        linea: t.linea,
                        children: Some(if let Some(n) = nodo { vec![n] } else { vec![] }),
                    },
                    AstNode {
                        name: "Der".to_string(),
                        linea: t.linea,
                        children: Some(if let Some(d) = der { vec![d] } else { vec![] }),
                    },
                ]),
            });
        }
        nodo
    }

    fn expresion_simple(&mut self) -> Option<AstNode> {
        let mut nodo = self.termino();
        while ["+", "-"].contains(&self.current().lexema.as_str()) {
            let t = self.current();
            self.advance();
            let der = self.termino();
            nodo = Some(AstNode {
                name: format!("Operación Aditiva ({})", t.lexema),
                linea: t.linea,
                children: Some(vec![
                    AstNode {
                        name: "Izq".to_string(),
                        linea: t.linea,
                        children: Some(if let Some(n) = nodo { vec![n] } else { vec![] }),
                    },
                    AstNode {
                        name: "Der".to_string(),
                        linea: t.linea,
                        children: Some(if let Some(d) = der { vec![d] } else { vec![] }),
                    },
                ]),
            });
        }
        nodo
    }

    fn termino(&mut self) -> Option<AstNode> {
        let mut nodo = self.factor();
        while ["*", "/", "%"].contains(&self.current().lexema.as_str()) {
            let t = self.current();
            self.advance();
            let der = self.factor();
            nodo = Some(AstNode {
                name: format!("Operación Multiplicativa ({})", t.lexema),
                linea: t.linea,
                children: Some(vec![
                    AstNode {
                        name: "Izq".to_string(),
                        linea: t.linea,
                        children: Some(if let Some(n) = nodo { vec![n] } else { vec![] }),
                    },
                    AstNode {
                        name: "Der".to_string(),
                        linea: t.linea,
                        children: Some(if let Some(d) = der { vec![d] } else { vec![] }),
                    },
                ]),
            });
        }
        nodo
    }

    fn factor(&mut self) -> Option<AstNode> {
        let mut nodo = self.unaria();
        if self.current().lexema == "^" {
            let t = self.current();
            self.advance();
            let der = self.factor();
            nodo = Some(AstNode {
                name: "Potencia (^)".to_string(),
                linea: t.linea,
                children: Some(vec![
                    AstNode {
                        name: "Base".to_string(),
                        linea: t.linea,
                        children: Some(if let Some(n) = nodo { vec![n] } else { vec![] }),
                    },
                    AstNode {
                        name: "Exponente".to_string(),
                        linea: t.linea,
                        children: Some(if let Some(d) = der { vec![d] } else { vec![] }),
                    },
                ]),
            });
        }
        nodo
    }

    fn unaria(&mut self) -> Option<AstNode> {
        let t = self.current();

        let mut is_double_plus = false;
        let mut is_double_minus = false;

        if t.lexema == "+" && self.pos + 1 < self.total && self.tokens[self.pos + 1].lexema == "+" {
            is_double_plus = true;
        } else if t.lexema == "-" && self.pos + 1 < self.total && self.tokens[self.pos + 1].lexema == "-" {
            is_double_minus = true;
        }

        if is_double_plus {
            self.advance(); 
            self.advance(); 
            let nodo = self.unaria();
            return Some(AstNode {
                name: "Op Unaria (++)".to_string(),
                linea: t.linea,
                children: Some(if let Some(n) = nodo { vec![n] } else { vec![] }),
            });
        } else if is_double_minus {
            self.advance(); 
            self.advance(); 
            let nodo = self.unaria();
            return Some(AstNode {
                name: "Op Unaria (--)".to_string(),
                linea: t.linea,
                children: Some(if let Some(n) = nodo { vec![n] } else { vec![] }),
            });
        }

        if ["!", "-", "+", "++", "--"].contains(&t.lexema.as_str()) {
            self.advance();
            let nodo = self.unaria();
            return Some(AstNode {
                name: format!("Op Unaria ({})", t.lexema),
                linea: t.linea,
                children: Some(if let Some(n) = nodo { vec![n] } else { vec![] }),
            });
        }
        self.componente()
    }

    fn componente(&mut self) -> Option<AstNode> {
        let t = self.current();

        // Conversión explícita estilo C: (float)expr, (real)expr, (double)expr, (int)expr
        if t.lexema == "("
            && self.pos + 2 < self.total
            && matches!(
                self.tokens[self.pos + 1].lexema.as_str(),
                "float" | "real" | "double" | "int"
            )
            && self.tokens[self.pos + 2].lexema == ")"
        {
            let target = if self.tokens[self.pos + 1].lexema == "int" {
                "int"
            } else {
                "float"
            };
            self.advance(); // (
            self.advance(); // tipo
            self.advance(); // )
            let inner = self.unaria();
            return Some(AstNode {
                name: format!("Conversión ({})", target),
                linea: t.linea,
                children: Some(inner.into_iter().collect()),
            });
        }

        // Conversión explícita funcional (estilo Louden FLOAT(x) / float(x) / int(x))
        if matches!(t.lexema.as_str(), "float" | "real" | "double" | "int")
            && self.pos + 1 < self.total
            && self.tokens[self.pos + 1].lexema == "("
        {
            let target = if t.lexema == "int" { "int" } else { "float" };
            self.advance(); // tipo
            self.advance(); // (
            let inner = self.expresion();
            if !self.match_lexema(")") {
                self.synchronize();
            }
            return Some(AstNode {
                name: format!("Conversión ({})", target),
                linea: t.linea,
                children: Some(inner.into_iter().collect()),
            });
        }

        if t.lexema == "(" {
            self.advance();
            let exp = self.expresion();
            if !self.match_lexema(")") {
                self.synchronize();
            }
            return Some(AstNode {
                name: "Agrupación ( )".to_string(),
                linea: t.linea,
                children: Some(if let Some(e) = exp { vec![e] } else { vec![] }),
            });
        } else if t.tipo == "NUM_ENTERO" || t.tipo == "NUM_REAL" {
            self.advance();
            return Some(AstNode {
                name: format!("Número: {}", t.lexema),
                linea: t.linea,
                children: None,
            });
        } else if t.lexema == "true" || t.lexema == "false" {
            self.advance();
            return Some(AstNode {
                name: format!("Booleano: {}", t.lexema),
                linea: t.linea,
                children: None,
            });
        } else if t.tipo == "ID" {
            self.advance();
            return Some(AstNode {
                name: format!("Identificador: {}", t.lexema),
                linea: t.linea,
                children: None,
            });
        }

        self.error(&format!(
            "Se esperaba un componente válido. Se encontró '{}'",
            t.lexema
        ));
        None
    }

    // =========================================================================
    // EXTENSIONES DE C ESTÁNDAR (printf, scanf, for, return)
    // =========================================================================

    fn sent_printf(&mut self) -> AstNode {
        let t = self.current();
        self.advance(); // printf
        let mut args = Vec::new();
        if self.match_lexema("(") {
            while self.current().tipo != "EOF" && self.current().lexema != ")" {
                if self.current().tipo == "CADENA" {
                    let s = self.current();
                    self.advance();
                    if self.current().lexema == "," {
                        self.advance();
                    } else if args.is_empty() {
                        args.push(AstNode {
                            name: format!("Cadena: {}", s.lexema),
                            linea: s.linea,
                            children: None,
                        });
                    }
                } else {
                    if let Some(e) = self.expresion() {
                        args.push(e);
                    } else {
                        self.advance();
                    }
                    if self.current().lexema == "," {
                        self.advance();
                    }
                }
            }
            let _ = self.match_lexema(")");
        }
        let _ = self.match_lexema(";");
        AstNode {
            name: "Salida (cout)".to_string(),
            linea: t.linea,
            children: Some(args),
        }
    }

    fn sent_scanf(&mut self) -> AstNode {
        let t = self.current();
        self.advance(); // scanf
        let mut nodos = Vec::new();
        if self.match_lexema("(") {
            if self.current().tipo == "CADENA" {
                self.advance();
            }
            while self.current().tipo != "EOF" && self.current().lexema != ")" {
                if self.current().lexema == "," || self.current().lexema == "&" {
                    self.advance();
                    continue;
                }
                let id_tok = self.current();
                if id_tok.tipo == "ID" {
                    nodos.push(AstNode {
                        name: format!("Destino: {}", id_tok.lexema),
                        linea: id_tok.linea,
                        children: None,
                    });
                }
                self.advance();
            }
            let _ = self.match_lexema(")");
        }
        let _ = self.match_lexema(";");
        AstNode {
            name: "Entrada (cin)".to_string(),
            linea: t.linea,
            children: Some(nodos),
        }
    }

    fn sent_return(&mut self) -> AstNode {
        let t = self.current();
        self.advance(); // return
        let mut children = Vec::new();
        if self.current().lexema != ";" && self.current().tipo != "EOF" {
            if let Some(e) = self.expresion() {
                children.push(e);
            }
        }
        let _ = self.match_lexema(";");
        AstNode {
            name: "Retornar".to_string(),
            linea: t.linea,
            children: Some(children),
        }
    }

    fn sent_for_c(&mut self) -> AstNode {
        let t = self.current();
        self.advance(); // for
        let _ = self.match_lexema("(");
        let mut init_nodes = Vec::new();
        if self.current().lexema != ";" {
            if matches!(
                self.current().lexema.as_str(),
                "int" | "float" | "double" | "real"
            ) {
                init_nodes = self.declaracion_variable_con_init();
            } else if self.current().tipo == "ID" {
                init_nodes.push(self.asignacion());
            } else {
                while self.current().tipo != "EOF" && self.current().lexema != ";" {
                    self.advance();
                }
                let _ = self.match_lexema(";");
            }
        } else {
            self.advance();
        }
        let cond = if self.current().lexema != ";" {
            self.expresion()
        } else {
            None
        };
        let _ = self.match_lexema(";");
        let step = if self.current().lexema != ")" {
            let cur_t = self.current();
            if cur_t.lexema == "++" || cur_t.lexema == "--" {
                let op = cur_t.lexema.clone();
                self.advance();
                let id_t = self.current();
                if id_t.tipo == "ID" {
                    self.advance();
                    Some(AstNode {
                        name: "Asignación (=)".to_string(),
                        linea: id_t.linea,
                        children: Some(vec![
                            AstNode {
                                name: format!("Variable: {}", id_t.lexema),
                                linea: id_t.linea,
                                children: None,
                            },
                            AstNode {
                                name: "Valor".to_string(),
                                linea: id_t.linea,
                                children: Some(vec![AstNode {
                                    name: format!(
                                        "Operación Aditiva ({})",
                                        if op == "++" { "+" } else { "-" }
                                    ),
                                    linea: id_t.linea,
                                    children: Some(vec![
                                        AstNode {
                                            name: "Izq".to_string(),
                                            linea: id_t.linea,
                                            children: Some(vec![AstNode {
                                                name: format!("Identificador: {}", id_t.lexema),
                                                linea: id_t.linea,
                                                children: None,
                                            }]),
                                        },
                                        AstNode {
                                            name: "Der".to_string(),
                                            linea: id_t.linea,
                                            children: Some(vec![AstNode {
                                                name: "Número: 1".to_string(),
                                                linea: id_t.linea,
                                                children: None,
                                            }]),
                                        },
                                    ]),
                                }]),
                            },
                        ]),
                    })
                } else {
                    None
                }
            } else if cur_t.tipo == "ID" {
                let id_t = cur_t;
                self.advance();
                if self.current().lexema == "++" || self.current().lexema == "--" {
                    let op = self.current().lexema.clone();
                    self.advance();
                    Some(AstNode {
                        name: "Asignación (=)".to_string(),
                        linea: id_t.linea,
                        children: Some(vec![
                            AstNode {
                                name: format!("Variable: {}", id_t.lexema),
                                linea: id_t.linea,
                                children: None,
                            },
                            AstNode {
                                name: "Valor".to_string(),
                                linea: id_t.linea,
                                children: Some(vec![AstNode {
                                    name: format!(
                                        "Operación Aditiva ({})",
                                        if op == "++" { "+" } else { "-" }
                                    ),
                                    linea: id_t.linea,
                                    children: Some(vec![
                                        AstNode {
                                            name: "Izq".to_string(),
                                            linea: id_t.linea,
                                            children: Some(vec![AstNode {
                                                name: format!("Identificador: {}", id_t.lexema),
                                                linea: id_t.linea,
                                                children: None,
                                            }]),
                                        },
                                        AstNode {
                                            name: "Der".to_string(),
                                            linea: id_t.linea,
                                            children: Some(vec![AstNode {
                                                name: "Número: 1".to_string(),
                                                linea: id_t.linea,
                                                children: None,
                                            }]),
                                        },
                                    ]),
                                }]),
                            },
                        ]),
                    })
                } else if matches!(self.current().lexema.as_str(), "+=" | "-=" | "*=" | "/=") {
                    let op_lex = self.current().lexema.clone();
                    let op_char = &op_lex[0..1];
                    self.advance();
                    let val = self.expresion();
                    let op_name = if op_char == "+" || op_char == "-" {
                        format!("Operación Aditiva ({})", op_char)
                    } else {
                        format!("Operación Multiplicativa ({})", op_char)
                    };
                    Some(AstNode {
                        name: "Asignación (=)".to_string(),
                        linea: id_t.linea,
                        children: Some(vec![
                            AstNode {
                                name: format!("Variable: {}", id_t.lexema),
                                linea: id_t.linea,
                                children: None,
                            },
                            AstNode {
                                name: "Valor".to_string(),
                                linea: id_t.linea,
                                children: Some(vec![AstNode {
                                    name: op_name,
                                    linea: id_t.linea,
                                    children: Some(vec![
                                        AstNode {
                                            name: "Izq".to_string(),
                                            linea: id_t.linea,
                                            children: Some(vec![AstNode {
                                                name: format!("Identificador: {}", id_t.lexema),
                                                linea: id_t.linea,
                                                children: None,
                                            }]),
                                        },
                                        AstNode {
                                            name: "Der".to_string(),
                                            linea: id_t.linea,
                                            children: Some(val.into_iter().collect()),
                                        },
                                    ]),
                                }]),
                            },
                        ]),
                    })
                } else if self.current().lexema == "=" {
                    self.advance();
                    let val = self.expresion();
                    Some(AstNode {
                        name: "Asignación (=)".to_string(),
                        linea: id_t.linea,
                        children: Some(vec![
                            AstNode {
                                name: format!("Variable: {}", id_t.lexema),
                                linea: id_t.linea,
                                children: None,
                            },
                            AstNode {
                                name: "Valor".to_string(),
                                linea: id_t.linea,
                                children: Some(val.into_iter().collect()),
                            },
                        ]),
                    })
                } else {
                    None
                }
            } else {
                None
            }
        } else {
            None
        };
        while self.current().tipo != "EOF" && self.current().lexema != ")" {
            self.advance();
        }
        let _ = self.match_lexema(")");

        let mut cuerpo = if self.current().lexema == "{" {
            self.advance();
            let c = self.lista_sentencias(&[]);
            let _ = self.match_lexema("}");
            c
        } else {
            self.sentencia().into_iter().collect()
        };
        if let Some(s) = step {
            cuerpo.push(s);
        }

        let while_node = AstNode {
            name: "Bucle WHILE".to_string(),
            linea: t.linea,
            children: Some(vec![
                AstNode {
                    name: "Condición".to_string(),
                    linea: t.linea,
                    children: Some(cond.into_iter().collect()),
                },
                AstNode {
                    name: "Cuerpo".to_string(),
                    linea: t.linea,
                    children: Some(cuerpo),
                },
            ]),
        };

        let mut children = init_nodes;
        children.push(while_node);

        AstNode {
            name: "Bucle FOR".to_string(),
            linea: t.linea,
            children: Some(children),
        }
    }

    fn sent_switch_c(&mut self) -> AstNode {
        let t = self.current();
        self.advance(); // switch
        let _ = self.match_lexema("(");
        let switch_expr = self.expresion();
        let _ = self.match_lexema(")");
        if !self.match_lexema("{") {
            self.synchronize();
            return AstNode {
                name: "Sentencia SWITCH".to_string(),
                linea: t.linea,
                children: None,
            };
        }

        let mut cases: Vec<(Vec<AstNode>, Vec<AstNode>, usize)> = Vec::new();
        let mut default_body: Vec<AstNode> = Vec::new();

        while self.current().tipo != "EOF" && self.current().lexema != "}" {
            if self.current().lexema == "case" {
                let case_linea = self.current().linea;
                let mut case_vals: Vec<AstNode> = Vec::new();
                while self.current().lexema == "case" {
                    self.advance(); // case
                    if let Some(val_exp) = self.expresion() {
                        case_vals.push(val_exp);
                    }
                    if !self.match_lexema(":") {
                        self.panic_mode = false;
                    }
                }
                let mut body = Vec::new();
                while self.current().tipo != "EOF"
                    && !matches!(self.current().lexema.as_str(), "case" | "default" | "}")
                {
                    if self.current().lexema == "break" {
                        self.advance();
                        if self.current().lexema == ";" {
                            self.advance();
                        }
                        break;
                    }
                    if let Some(s) = self.sentencia() {
                        body.push(s);
                    }
                    if self.panic_mode {
                        self.synchronize();
                    }
                }
                cases.push((case_vals, body, case_linea));
            } else if self.current().lexema == "default" {
                self.advance(); // default
                if !self.match_lexema(":") {
                    self.panic_mode = false;
                }
                while self.current().tipo != "EOF"
                    && !matches!(self.current().lexema.as_str(), "case" | "default" | "}")
                {
                    if self.current().lexema == "break" {
                        self.advance();
                        if self.current().lexema == ";" {
                            self.advance();
                        }
                        break;
                    }
                    if let Some(s) = self.sentencia() {
                        default_body.push(s);
                    }
                    if self.panic_mode {
                        self.synchronize();
                    }
                }
            } else {
                self.error(&format!(
                    "Se esperaba 'case', 'default' o '}}' dentro de switch, se encontró '{}'",
                    self.current().lexema
                ));
                self.advance();
                self.panic_mode = false;
            }
        }
        let _ = self.match_lexema("}");

        let mut else_nodes = default_body;
        if let Some(sw_expr) = switch_expr {
            for (vals, body, c_linea) in cases.into_iter().rev() {
                if vals.is_empty() {
                    continue;
                }
                let mut cond_opt: Option<AstNode> = None;
                for v in vals {
                    let eq_node = AstNode {
                        name: "Operación Relacional (==)".to_string(),
                        linea: c_linea,
                        children: Some(vec![
                            AstNode {
                                name: "Izq".to_string(),
                                linea: c_linea,
                                children: Some(vec![sw_expr.clone()]),
                            },
                            AstNode {
                                name: "Der".to_string(),
                                linea: c_linea,
                                children: Some(vec![v]),
                            },
                        ]),
                    };
                    cond_opt = Some(match cond_opt {
                        None => eq_node,
                        Some(prev) => AstNode {
                            name: "Op Lógico (||)".to_string(),
                            linea: c_linea,
                            children: Some(vec![
                                AstNode {
                                    name: "Izq".to_string(),
                                    linea: c_linea,
                                    children: Some(vec![prev]),
                                },
                                AstNode {
                                    name: "Der".to_string(),
                                    linea: c_linea,
                                    children: Some(vec![eq_node]),
                                },
                            ]),
                        },
                    });
                }

                let mut if_ch = vec![
                    AstNode {
                        name: "Condición".to_string(),
                        linea: c_linea,
                        children: Some(cond_opt.into_iter().collect()),
                    },
                    AstNode {
                        name: "Bloque THEN".to_string(),
                        linea: c_linea,
                        children: Some(body),
                    },
                ];
                if !else_nodes.is_empty() {
                    if_ch.push(AstNode {
                        name: "Bloque ELSE".to_string(),
                        linea: c_linea,
                        children: Some(else_nodes),
                    });
                }
                else_nodes = vec![AstNode {
                    name: "Sentencia IF".to_string(),
                    linea: c_linea,
                    children: Some(if_ch),
                }];
            }
        }

        AstNode {
            name: "Sentencia SWITCH".to_string(),
            linea: t.linea,
            children: Some(else_nodes),
        }
    }

    // =========================================================================
    // PARSER OFICIAL DE TINY (Kenneth C. Louden)
    // =========================================================================

    fn programa_tiny(&mut self) -> AstNode {
        let linea = self.current().linea;
        let stmts = self.tiny_stmt_sequence(&[]);
        if self.current().tipo != "EOF" {
            self.error(&format!("Token inesperado '{}' fuera de sentencia TINY", self.current().lexema));
        }
        AstNode {
            name: "Programa TINY".to_string(),
            linea,
            children: Some(stmts),
        }
    }

    fn tiny_stmt_sequence(&mut self, stops: &[&str]) -> Vec<AstNode> {
        let mut stmts = Vec::new();
        while self.current().tipo != "EOF" && !stops.contains(&self.current().lexema.as_str()) {
            if self.current().lexema == ";" {
                self.advance();
                continue;
            }
            if let Some(s) = self.tiny_statement() {
                stmts.push(s);
            }
            if self.current().lexema == ";" {
                self.advance();
            } else if self.current().tipo != "EOF" && !stops.contains(&self.current().lexema.as_str()) {
                self.error(&format!("Se esperaba ';' antes de '{}'", self.current().lexema));
                self.advance();
            }
        }
        stmts
    }

    fn tiny_statement(&mut self) -> Option<AstNode> {
        let t = self.current();
        match t.lexema.as_str() {
            "if" => Some(self.tiny_if_stmt()),
            "repeat" => Some(self.tiny_repeat_stmt()),
            "read" => Some(self.tiny_read_stmt()),
            "write" => Some(self.tiny_write_stmt()),
            _ if t.tipo == "ID" => Some(self.tiny_assign_stmt()),
            _ => {
                self.error(&format!("Sentencia TINY inválida: '{}'", t.lexema));
                self.advance();
                None
            }
        }
    }

    fn tiny_if_stmt(&mut self) -> AstNode {
        let t = self.current();
        self.advance(); // if
        let cond = self.tiny_exp();
        if self.current().lexema == "then" {
            self.advance();
        } else {
            self.error("Se esperaba 'then' en sentencia if de TINY");
        }
        let then_stmts = self.tiny_stmt_sequence(&["else", "end"]);
        let mut children = vec![
            AstNode {
                name: "Condición".to_string(),
                linea: t.linea,
                children: Some(cond.into_iter().collect()),
            },
            AstNode {
                name: "Bloque THEN".to_string(),
                linea: t.linea,
                children: Some(then_stmts),
            },
        ];
        if self.current().lexema == "else" {
            self.advance();
            let else_stmts = self.tiny_stmt_sequence(&["end"]);
            children.push(AstNode {
                name: "Bloque ELSE".to_string(),
                linea: t.linea,
                children: Some(else_stmts),
            });
        }
        if self.current().lexema == "end" {
            self.advance();
        } else {
            self.error("Se esperaba 'end' al finalizar el if de TINY");
        }
        AstNode {
            name: "Sentencia IF".to_string(),
            linea: t.linea,
            children: Some(children),
        }
    }

    fn tiny_repeat_stmt(&mut self) -> AstNode {
        let t = self.current();
        self.advance(); // repeat
        let body = self.tiny_stmt_sequence(&["until"]);
        let mut linea_cond = t.linea;
        if self.current().lexema == "until" {
            linea_cond = self.current().linea;
            self.advance();
        } else {
            self.error("Se esperaba 'until' en bucle repeat de TINY");
        }
        let cond = self.tiny_exp();
        AstNode {
            name: "Bucle DO-UNTIL".to_string(),
            linea: t.linea,
            children: Some(vec![
                AstNode {
                    name: "Cuerpo".to_string(),
                    linea: t.linea,
                    children: Some(body),
                },
                AstNode {
                    name: "Condición".to_string(),
                    linea: linea_cond,
                    children: Some(cond.into_iter().collect()),
                },
            ]),
        }
    }

    fn tiny_assign_stmt(&mut self) -> AstNode {
        let t = self.current();
        self.advance(); // ID
        if self.current().lexema == ":=" {
            self.advance();
        } else {
            self.error("Se esperaba ':=' en asignación TINY");
        }
        let exp = self.tiny_exp();
        AstNode {
            name: format!("Asignación: {}", t.lexema),
            linea: t.linea,
            children: Some(exp.into_iter().collect()),
        }
    }

    fn tiny_read_stmt(&mut self) -> AstNode {
        let t = self.current();
        self.advance(); // read
        let id_tok = self.current();
        let mut children = Vec::new();
        if id_tok.tipo == "ID" {
            children.push(AstNode {
                name: format!("Destino: {}", id_tok.lexema),
                linea: id_tok.linea,
                children: None,
            });
            self.advance();
        } else {
            self.error("Se esperaba un identificador después de 'read'");
        }
        AstNode {
            name: "Entrada (cin)".to_string(),
            linea: t.linea,
            children: Some(children),
        }
    }

    fn tiny_write_stmt(&mut self) -> AstNode {
        let t = self.current();
        self.advance(); // write
        let exp = self.tiny_exp();
        AstNode {
            name: "Salida (cout)".to_string(),
            linea: t.linea,
            children: Some(exp.into_iter().collect()),
        }
    }

    fn tiny_exp(&mut self) -> Option<AstNode> {
        let mut izq = self.tiny_simple_exp()?;
        if self.current().lexema == "<" || self.current().lexema == "=" {
            let op = self.current();
            self.advance();
            let der = self.tiny_simple_exp()?;
            let op_label = if op.lexema == "=" { "==" } else { "<" };
            izq = AstNode {
                name: format!("Operación Relacional: {}", op_label),
                linea: op.linea,
                children: Some(vec![
                    AstNode { name: "Izq".to_string(), linea: op.linea, children: Some(vec![izq]) },
                    AstNode { name: "Der".to_string(), linea: op.linea, children: Some(vec![der]) },
                ]),
            };
        }
        Some(izq)
    }

    fn tiny_simple_exp(&mut self) -> Option<AstNode> {
        let mut izq = self.tiny_term()?;
        while self.current().lexema == "+" || self.current().lexema == "-" {
            let op = self.current();
            self.advance();
            let der = self.tiny_term()?;
            izq = AstNode {
                name: format!("Operación Aditiva: {}", op.lexema),
                linea: op.linea,
                children: Some(vec![
                    AstNode { name: "Izq".to_string(), linea: op.linea, children: Some(vec![izq]) },
                    AstNode { name: "Der".to_string(), linea: op.linea, children: Some(vec![der]) },
                ]),
            };
        }
        Some(izq)
    }

    fn tiny_term(&mut self) -> Option<AstNode> {
        let mut izq = self.tiny_factor()?;
        while self.current().lexema == "*" || self.current().lexema == "/" {
            let op = self.current();
            self.advance();
            let der = self.tiny_factor()?;
            izq = AstNode {
                name: format!("Operación Multiplicativa: {}", op.lexema),
                linea: op.linea,
                children: Some(vec![
                    AstNode { name: "Izq".to_string(), linea: op.linea, children: Some(vec![izq]) },
                    AstNode { name: "Der".to_string(), linea: op.linea, children: Some(vec![der]) },
                ]),
            };
        }
        Some(izq)
    }

    fn tiny_factor(&mut self) -> Option<AstNode> {
        let t = self.current();
        if t.lexema == "(" {
            self.advance();
            let e = self.tiny_exp();
            if self.current().lexema == ")" {
                self.advance();
            } else {
                self.error("Se esperaba ')' en expresión TINY");
            }
            return Some(AstNode {
                name: "Agrupación ( )".to_string(),
                linea: t.linea,
                children: Some(e.into_iter().collect()),
            });
        } else if t.lexema == "-" {
            self.advance();
            let inner = self.tiny_factor();
            return Some(AstNode {
                name: "Op Unaria (-)".to_string(),
                linea: t.linea,
                children: Some(inner.into_iter().collect()),
            });
        } else if t.tipo == "NUM_ENTERO" || t.tipo == "NUM_REAL" {
            self.advance();
            return Some(AstNode {
                name: format!("Número: {}", t.lexema),
                linea: t.linea,
                children: None,
            });
        } else if t.tipo == "ID" {
            self.advance();
            return Some(AstNode {
                name: format!("Identificador: {}", t.lexema),
                linea: t.linea,
                children: None,
            });
        }
        self.error(&format!("Factor inválido en TINY: '{}'", t.lexema));
        self.advance();
        None
    }

    // =========================================================================
    // PARSER DE PYTHON
    // =========================================================================

    fn programa_python(&mut self) -> AstNode {
        let linea = self.current().linea;
        let stmts = self.py_stmt_list(false);
        AstNode {
            name: "Programa Python".to_string(),
            linea,
            children: Some(stmts),
        }
    }

    fn py_skip_newlines(&mut self) {
        while self.current().tipo == "NEWLINE" {
            self.advance();
        }
    }

    fn py_stmt_list(&mut self, in_block: bool) -> Vec<AstNode> {
        let mut stmts = Vec::new();
        loop {
            self.py_skip_newlines();
            let t = self.current();
            if t.tipo == "EOF" || (in_block && t.tipo == "DEDENT") {
                break;
            }
            if t.tipo == "DEDENT" {
                self.advance();
                continue;
            }
            if let Some(s) = self.py_stmt() {
                stmts.push(s);
            }
        }
        stmts
    }

    fn py_block(&mut self) -> Vec<AstNode> {
        self.py_skip_newlines();
        if self.current().tipo == "INDENT" {
            self.advance();
            let body = self.py_stmt_list(true);
            if self.current().tipo == "DEDENT" {
                self.advance();
            }
            body
        } else {
            self.error("Se esperaba bloque indentado en Python");
            Vec::new()
        }
    }

    fn py_stmt(&mut self) -> Option<AstNode> {
        let t = self.current();
        match t.lexema.as_str() {
            "if" => Some(self.py_if()),
            "while" => Some(self.py_while()),
            "for" => Some(self.py_for()),
            "def" => Some(self.py_def()),
            "print" => Some(self.py_print()),
            "return" => {
                self.advance();
                let mut ch = Vec::new();
                if self.current().tipo != "NEWLINE" && self.current().tipo != "EOF" {
                    if let Some(e) = self.py_exp() {
                        ch.push(e);
                    }
                }
                self.py_skip_newlines();
                Some(AstNode { name: "Retornar".to_string(), linea: t.linea, children: Some(ch) })
            }
            "pass" | "break" | "continue" => {
                self.advance();
                self.py_skip_newlines();
                Some(AstNode { name: format!("Sentencia: {}", t.lexema), linea: t.linea, children: None })
            }
            _ if t.tipo == "ID" => Some(self.py_assign()),
            _ => {
                self.error(&format!("Sentencia Python inválida: '{}'", t.lexema));
                self.advance();
                self.py_skip_newlines();
                None
            }
        }
    }

    fn py_if(&mut self) -> AstNode {
        let t = self.current();
        self.advance(); // if o elif
        let cond = self.py_exp();
        if !self.match_lexema(":") {
            self.panic_mode = false;
        }
        let then_body = self.py_block();
        let mut children = vec![
            AstNode { name: "Condición".to_string(), linea: t.linea, children: Some(cond.into_iter().collect()) },
            AstNode { name: "Bloque THEN".to_string(), linea: t.linea, children: Some(then_body) },
        ];
        self.py_skip_newlines();
        if self.current().lexema == "elif" {
            let elif_node = self.py_if();
            children.push(AstNode { name: "Bloque ELSE".to_string(), linea: elif_node.linea, children: Some(vec![elif_node]) });
        } else if self.current().lexema == "else" {
            let te = self.current();
            self.advance();
            let _ = self.match_lexema(":");
            let else_body = self.py_block();
            children.push(AstNode { name: "Bloque ELSE".to_string(), linea: te.linea, children: Some(else_body) });
        }
        AstNode { name: "Sentencia IF".to_string(), linea: t.linea, children: Some(children) }
    }

    fn py_while(&mut self) -> AstNode {
        let t = self.current();
        self.advance();
        let cond = self.py_exp();
        let _ = self.match_lexema(":");
        let body = self.py_block();
        AstNode {
            name: "Bucle WHILE".to_string(),
            linea: t.linea,
            children: Some(vec![
                AstNode { name: "Condición".to_string(), linea: t.linea, children: Some(cond.into_iter().collect()) },
                AstNode { name: "Cuerpo".to_string(), linea: t.linea, children: Some(body) },
            ]),
        }
    }

    fn py_for(&mut self) -> AstNode {
        let t = self.current();
        self.advance(); // for
        let var_tok = self.current();
        let var_name = if var_tok.tipo == "ID" {
            self.advance();
            var_tok.lexema
        } else {
            "_".to_string()
        };
        let _ = self.match_lexema("in");
        let mut start_node = AstNode { name: "Número: 0".to_string(), linea: t.linea, children: None };
        let mut end_node = AstNode { name: "Número: 10".to_string(), linea: t.linea, children: None };
        if self.current().lexema == "range" {
            self.advance();
            if self.match_lexema("(") {
                if let Some(a) = self.py_exp() {
                    if self.current().lexema == "," {
                        self.advance();
                        start_node = a;
                        if let Some(b) = self.py_exp() {
                            end_node = b;
                        }
                    } else {
                        end_node = a;
                    }
                }
                while self.current().tipo != "EOF" && self.current().lexema != ")" && self.current().tipo != "NEWLINE" {
                    self.advance();
                }
                let _ = self.match_lexema(")");
            }
        } else {
            while self.current().tipo != "EOF" && self.current().lexema != ":" && self.current().tipo != "NEWLINE" {
                self.advance();
            }
        }
        let _ = self.match_lexema(":");
        let mut body = self.py_block();
        body.push(AstNode {
            name: format!("Asignación: {}", var_name),
            linea: t.linea,
            children: Some(vec![AstNode {
                name: "Operación Aditiva: +".to_string(),
                linea: t.linea,
                children: Some(vec![
                    AstNode { name: "Izq".to_string(), linea: t.linea, children: Some(vec![AstNode { name: format!("Identificador: {}", var_name), linea: t.linea, children: None }]) },
                    AstNode { name: "Der".to_string(), linea: t.linea, children: Some(vec![AstNode { name: "Número: 1".to_string(), linea: t.linea, children: None }]) },
                ]),
            }]),
        });
        let init_node = AstNode {
            name: format!("Asignación: {}", var_name),
            linea: t.linea,
            children: Some(vec![start_node]),
        };
        let while_node = AstNode {
            name: "Bucle WHILE".to_string(),
            linea: t.linea,
            children: Some(vec![
                AstNode {
                    name: "Condición".to_string(),
                    linea: t.linea,
                    children: Some(vec![AstNode {
                        name: "Operación Relacional: <".to_string(),
                        linea: t.linea,
                        children: Some(vec![
                            AstNode { name: "Izq".to_string(), linea: t.linea, children: Some(vec![AstNode { name: format!("Identificador: {}", var_name), linea: t.linea, children: None }]) },
                            AstNode { name: "Der".to_string(), linea: t.linea, children: Some(vec![end_node]) },
                        ]),
                    }]),
                },
                AstNode { name: "Cuerpo".to_string(), linea: t.linea, children: Some(body) },
            ]),
        };
        AstNode { name: "Bucle FOR".to_string(), linea: t.linea, children: Some(vec![init_node, while_node]) }
    }

    fn py_def(&mut self) -> AstNode {
        let t = self.current();
        self.advance(); // def
        let fname = self.current().lexema.clone();
        self.advance();
        while self.current().tipo != "EOF" && self.current().lexema != ":" && self.current().tipo != "NEWLINE" {
            self.advance();
        }
        let _ = self.match_lexema(":");
        let body = self.py_block();
        AstNode {
            name: format!("Función: {}", fname),
            linea: t.linea,
            children: Some(body),
        }
    }

    fn py_print(&mut self) -> AstNode {
        let t = self.current();
        self.advance(); // print
        let mut args = Vec::new();
        if self.match_lexema("(") {
            while self.current().tipo != "EOF" && self.current().lexema != ")" && self.current().tipo != "NEWLINE" {
                if let Some(e) = self.py_exp() {
                    args.push(e);
                } else {
                    self.advance();
                }
                if self.current().lexema == "," {
                    self.advance();
                }
            }
            let _ = self.match_lexema(")");
        }
        self.py_skip_newlines();
        AstNode {
            name: "Salida (cout)".to_string(),
            linea: t.linea,
            children: Some(args),
        }
    }

    fn py_assign(&mut self) -> AstNode {
        let t = self.current();
        self.advance(); // ID
        let op_tok = self.current();
        if op_tok.tipo != "ASIGNACION" {
            self.error("Se esperaba '=' en asignación Python");
        } else {
            self.advance();
        }
        // Detectar patrón x = float(input(...))
        if op_tok.lexema == "="
            && self.current().lexema == "float"
            && self.pos + 2 < self.total
            && self.tokens[self.pos + 2].lexema == "input"
        {
            while self.current().tipo != "NEWLINE" && self.current().tipo != "EOF" {
                self.advance();
            }
            self.py_skip_newlines();
            return AstNode {
                name: "Entrada (cin)".to_string(),
                linea: t.linea,
                children: Some(vec![AstNode {
                    name: format!("Destino (float): {}", t.lexema),
                    linea: t.linea,
                    children: None,
                }]),
            };
        }
        // Detectar patrón x = int(input(...)) o x = input(...)
        if op_tok.lexema == "="
            && self.current().lexema == "int"
            && self.pos + 2 < self.total
            && self.tokens[self.pos + 2].lexema == "input"
        {
            while self.current().tipo != "NEWLINE" && self.current().tipo != "EOF" {
                self.advance();
            }
            self.py_skip_newlines();
            return AstNode {
                name: "Entrada (cin)".to_string(),
                linea: t.linea,
                children: Some(vec![AstNode {
                    name: format!("Destino: {}", t.lexema),
                    linea: t.linea,
                    children: None,
                }]),
            };
        }
        if op_tok.lexema == "=" && self.current().lexema == "input" {
            while self.current().tipo != "NEWLINE" && self.current().tipo != "EOF" {
                self.advance();
            }
            self.py_skip_newlines();
            return AstNode {
                name: "Entrada (cin)".to_string(),
                linea: t.linea,
                children: Some(vec![AstNode {
                    name: format!("Destino: {}", t.lexema),
                    linea: t.linea,
                    children: None,
                }]),
            };
        }
        let exp = self.py_exp();
        self.py_skip_newlines();
        if matches!(op_tok.lexema.as_str(), "+=" | "-=" | "*=" | "/=") {
            let op_char = &op_tok.lexema[0..1];
            let node_name = if op_char == "+" || op_char == "-" {
                format!("Operación Aditiva: {}", op_char)
            } else {
                format!("Operación Multiplicativa: {}", op_char)
            };
            let desugared = AstNode {
                name: node_name,
                linea: t.linea,
                children: Some(vec![
                    AstNode {
                        name: "Izq".to_string(),
                        linea: t.linea,
                        children: Some(vec![AstNode {
                            name: format!("Identificador: {}", t.lexema),
                            linea: t.linea,
                            children: None,
                        }]),
                    },
                    AstNode {
                        name: "Der".to_string(),
                        linea: t.linea,
                        children: Some(exp.into_iter().collect()),
                    },
                ]),
            };
            return AstNode {
                name: format!("Asignación: {}", t.lexema),
                linea: t.linea,
                children: Some(vec![desugared]),
            };
        }
        AstNode {
            name: format!("Asignación: {}", t.lexema),
            linea: t.linea,
            children: Some(exp.into_iter().collect()),
        }
    }

    fn py_exp(&mut self) -> Option<AstNode> {
        self.py_or()
    }

    fn py_or(&mut self) -> Option<AstNode> {
        let mut izq = self.py_and()?;
        while self.current().lexema == "or" {
            let op = self.current();
            self.advance();
            let der = self.py_and()?;
            izq = AstNode {
                name: "Op Lógico: ||".to_string(),
                linea: op.linea,
                children: Some(vec![
                    AstNode { name: "Izq".to_string(), linea: op.linea, children: Some(vec![izq]) },
                    AstNode { name: "Der".to_string(), linea: op.linea, children: Some(vec![der]) },
                ]),
            };
        }
        Some(izq)
    }

    fn py_and(&mut self) -> Option<AstNode> {
        let mut izq = self.py_rel()?;
        while self.current().lexema == "and" {
            let op = self.current();
            self.advance();
            let der = self.py_rel()?;
            izq = AstNode {
                name: "Op Lógico: &&".to_string(),
                linea: op.linea,
                children: Some(vec![
                    AstNode { name: "Izq".to_string(), linea: op.linea, children: Some(vec![izq]) },
                    AstNode { name: "Der".to_string(), linea: op.linea, children: Some(vec![der]) },
                ]),
            };
        }
        Some(izq)
    }

    fn py_rel(&mut self) -> Option<AstNode> {
        let mut izq = self.py_add()?;
        if ["<", ">", "<=", ">=", "==", "!="].contains(&self.current().lexema.as_str()) {
            let op = self.current();
            self.advance();
            let der = self.py_add()?;
            izq = AstNode {
                name: format!("Operación Relacional: {}", op.lexema),
                linea: op.linea,
                children: Some(vec![
                    AstNode { name: "Izq".to_string(), linea: op.linea, children: Some(vec![izq]) },
                    AstNode { name: "Der".to_string(), linea: op.linea, children: Some(vec![der]) },
                ]),
            };
        }
        Some(izq)
    }

    fn py_add(&mut self) -> Option<AstNode> {
        let mut izq = self.py_mul()?;
        while self.current().lexema == "+" || self.current().lexema == "-" {
            let op = self.current();
            self.advance();
            let der = self.py_mul()?;
            izq = AstNode {
                name: format!("Operación Aditiva: {}", op.lexema),
                linea: op.linea,
                children: Some(vec![
                    AstNode { name: "Izq".to_string(), linea: op.linea, children: Some(vec![izq]) },
                    AstNode { name: "Der".to_string(), linea: op.linea, children: Some(vec![der]) },
                ]),
            };
        }
        Some(izq)
    }

    fn py_mul(&mut self) -> Option<AstNode> {
        let mut izq = self.py_unary()?;
        while ["*", "/", "//", "%"].contains(&self.current().lexema.as_str()) {
            let op = self.current();
            self.advance();
            let der = self.py_unary()?;
            izq = AstNode {
                name: format!("Operación Multiplicativa: {}", op.lexema),
                linea: op.linea,
                children: Some(vec![
                    AstNode { name: "Izq".to_string(), linea: op.linea, children: Some(vec![izq]) },
                    AstNode { name: "Der".to_string(), linea: op.linea, children: Some(vec![der]) },
                ]),
            };
        }
        Some(izq)
    }

    fn py_unary(&mut self) -> Option<AstNode> {
        let t = self.current();
        if t.lexema == "-" || t.lexema == "+" || t.lexema == "not" {
            let sym = if t.lexema == "not" { "!" } else { t.lexema.as_str() };
            self.advance();
            let inner = self.py_unary()?;
            return Some(AstNode {
                name: format!("Op Unaria ({})", sym),
                linea: t.linea,
                children: Some(vec![inner]),
            });
        }
        self.py_atom()
    }

    fn py_atom(&mut self) -> Option<AstNode> {
        let t = self.current();
        if matches!(t.lexema.as_str(), "float" | "int")
            && self.pos + 1 < self.total
            && self.tokens[self.pos + 1].lexema == "("
        {
            let target = t.lexema.clone();
            self.advance(); // float/int
            self.advance(); // (
            let inner = self.py_exp();
            let _ = self.match_lexema(")");
            return Some(AstNode {
                name: format!("Conversión ({})", target),
                linea: t.linea,
                children: Some(inner.into_iter().collect()),
            });
        }
        if t.lexema == "(" {
            self.advance();
            let e = self.py_exp();
            let _ = self.match_lexema(")");
            Some(AstNode { name: "Agrupación ( )".to_string(), linea: t.linea, children: Some(e.into_iter().collect()) })
        } else if t.tipo == "NUM_ENTERO" || t.tipo == "NUM_REAL" {
            self.advance();
            Some(AstNode { name: format!("Número: {}", t.lexema), linea: t.linea, children: None })
        } else if t.lexema == "True" || t.lexema == "False" {
            self.advance();
            Some(AstNode { name: format!("Booleano: {}", t.lexema.to_lowercase()), linea: t.linea, children: None })
        } else if t.tipo == "CADENA" {
            self.advance();
            Some(AstNode { name: format!("Cadena: {}", t.lexema), linea: t.linea, children: None })
        } else if t.tipo == "ID" {
            self.advance();
            Some(AstNode { name: format!("Identificador: {}", t.lexema), linea: t.linea, children: None })
        } else {
            self.error(&format!("Token inesperado en expresión Python: '{}'", t.lexema));
            self.advance();
            None
        }
    }

    // =========================================================================
    // PARSER DE RUBY
    // =========================================================================

    fn programa_ruby(&mut self) -> AstNode {
        let linea = self.current().linea;
        let stmts = self.rb_stmt_list(&[]);
        AstNode {
            name: "Programa Ruby".to_string(),
            linea,
            children: Some(stmts),
        }
    }

    fn rb_skip_seps(&mut self) {
        while self.current().tipo == "NEWLINE" || self.current().lexema == ";" {
            self.advance();
        }
    }

    fn rb_is_stmt_end(&self) -> bool {
        let t = self.current();
        t.tipo == "EOF"
            || t.tipo == "NEWLINE"
            || matches!(t.lexema.as_str(), ";" | "end" | "else" | "elsif" | "when" | "}")
    }

    fn rb_stmt_list(&mut self, stops: &[&str]) -> Vec<AstNode> {
        let mut stmts = Vec::new();
        loop {
            self.rb_skip_seps();
            let t = self.current();
            if t.tipo == "EOF" || stops.contains(&t.lexema.as_str()) {
                break;
            }
            let pos_before = self.pos;
            if let Some(s) = self.rb_stmt() {
                stmts.push(s);
            }
            if self.pos == pos_before && self.current().tipo != "EOF" {
                self.advance();
            }
        }
        stmts
    }

    fn rb_peek(&self, offset: usize) -> Option<&Token> {
        self.tokens.get(self.pos + offset)
    }

    fn rb_is_paren_range_each(&self) -> bool {
        if self.current().lexema != "(" {
            return false;
        }
        let mut depth = 0usize;
        let mut has_range = false;
        let mut i = self.pos;
        while i < self.total {
            let tok = &self.tokens[i];
            if tok.tipo == "NEWLINE" || tok.tipo == "EOF" {
                return false;
            }
            if tok.lexema == "(" {
                depth += 1;
            } else if tok.lexema == ")" {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    if let (Some(dot), Some(m)) = (self.tokens.get(i + 1), self.tokens.get(i + 2)) {
                        return has_range && dot.lexema == "." && m.lexema == "each";
                    }
                    return false;
                }
            } else if depth == 1 && tok.tipo == "RANGO" {
                has_range = true;
            }
            i += 1;
        }
        false
    }

    fn rb_is_call_parens_before_sep(&self) -> bool {
        if self.current().lexema != "(" {
            return false;
        }
        let mut depth = 0usize;
        let mut has_comma = false;
        let mut i = self.pos;
        while i < self.total {
            let tok = &self.tokens[i];
            if tok.tipo == "NEWLINE" || tok.tipo == "EOF" {
                return false;
            }
            if tok.lexema == "(" {
                depth += 1;
            } else if tok.lexema == "," && depth == 1 {
                has_comma = true;
            } else if tok.lexema == ")" {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    if has_comma {
                        return true;
                    }
                    let next = self.tokens.get(i + 1).map(|t| t.lexema.as_str()).unwrap_or("EOF");
                    let next_type = self.tokens.get(i + 1).map(|t| t.tipo.as_str()).unwrap_or("EOF");
                    return next_type == "NEWLINE"
                        || next_type == "EOF"
                        || matches!(next, ";" | "if" | "unless" | "end" | "}");
                }
            }
            i += 1;
        }
        false
    }

    fn rb_stmt(&mut self) -> Option<AstNode> {
        let t = self.current();
        let mut stmt = match t.lexema.as_str() {
            "if" => Some(self.rb_if(false)),
            "unless" => Some(self.rb_if(true)),
            "while" => Some(self.rb_while(false)),
            "until" => Some(self.rb_while(true)),
            "for" => Some(self.rb_for()),
            "case" => Some(self.rb_case()),
            "def" => Some(self.rb_def()),
            "class" | "module" => Some(self.rb_class()),
            "puts" | "print" => Some(self.rb_puts()),
            "require" | "include" | "attr_reader" | "attr_writer" | "attr_accessor" => {
                Some(self.rb_directive())
            }
            "private" | "protected" | "public" => {
                self.advance();
                Some(AstNode {
                    name: format!("Visibilidad: {}", t.lexema),
                    linea: t.linea,
                    children: None,
                })
            }
            "return" | "yield" => {
                self.advance();
                let mut ch = Vec::new();
                if !self.rb_is_stmt_end()
                    && self.current().lexema != "if"
                    && self.current().lexema != "unless"
                {
                    if let Some(e) = self.rb_exp() {
                        ch.push(e);
                    }
                }
                let label = if t.lexema == "return" { "Retornar" } else { "Yield" };
                Some(AstNode {
                    name: label.to_string(),
                    linea: t.linea,
                    children: if ch.is_empty() { None } else { Some(ch) },
                })
            }
            "break" | "next" => {
                self.advance();
                Some(AstNode {
                    name: format!("Sentencia: {}", t.lexema),
                    linea: t.linea,
                    children: None,
                })
            }
            _ => {
                // `N.times { |i| ... }`
                if t.tipo == "NUM_ENTERO"
                    && self.rb_peek(1).map(|x| x.lexema.as_str()) == Some(".")
                    && self.rb_peek(2).map(|x| x.lexema.as_str()) == Some("times")
                {
                    Some(self.rb_times_loop())
                } else if self.rb_is_paren_range_each() {
                    Some(self.rb_range_each_loop())
                } else if matches!(
                    t.tipo.as_str(),
                    "ID" | "SIGIL_INSTANCIA" | "SIGIL_CLASE" | "SIGIL_GLOBAL" | "CONSTANTE"
                ) && self
                    .rb_peek(1)
                    .map(|x| x.tipo == "ASIGNACION")
                    .unwrap_or(false)
                {
                    Some(self.rb_assign())
                } else if t.tipo == "ID" && self.rb_peek(1).map(|x| x.lexema.as_str()) == Some(".")
                {
                    // Método/iterador sobre variable u objeto, p.ej. `frutas << "mango"` o `arr.each { ... }`
                    let exp = self.rb_exp();
                    exp.map(|e| AstNode {
                        name: "Expresión".to_string(),
                        linea: t.linea,
                        children: Some(vec![e]),
                    })
                } else if matches!(
                    t.tipo.as_str(),
                    "ID" | "NUM_ENTERO" | "NUM_REAL" | "CADENA" | "SIMBOLO_RUBY" | "SIGIL_INSTANCIA" | "SIGIL_CLASE" | "SIGIL_GLOBAL" | "CONSTANTE"
                ) || matches!(t.lexema.as_str(), "(" | "[" | "{" | "true" | "false" | "nil" | "super" | "!")
                {
                    let exp = self.rb_exp();
                    exp.map(|e| AstNode {
                        name: "Expresión".to_string(),
                        linea: t.linea,
                        children: Some(vec![e]),
                    })
                } else {
                    self.error(&format!("Sentencia Ruby inválida: '{}'", t.lexema));
                    self.advance();
                    None
                }
            }
        };

        // Modificadores trailing en la misma línea: `sentencia if cond` / `sentencia unless cond`
        if let Some(inner) = stmt.take() {
            let mod_tok = self.current();
            if mod_tok.lexema == "if" || mod_tok.lexema == "unless" {
                let is_unless = mod_tok.lexema == "unless";
                self.advance();
                let cond_opt = self.rb_exp().map(|c| {
                    if is_unless {
                        AstNode {
                            name: "Op Unaria (!)".to_string(),
                            linea: mod_tok.linea,
                            children: Some(vec![c]),
                        }
                    } else {
                        c
                    }
                });
                stmt = Some(AstNode {
                    name: "Sentencia IF".to_string(),
                    linea: mod_tok.linea,
                    children: Some(vec![
                        AstNode {
                            name: "Condición".to_string(),
                            linea: mod_tok.linea,
                            children: Some(cond_opt.into_iter().collect()),
                        },
                        AstNode {
                            name: "Bloque THEN".to_string(),
                            linea: inner.linea,
                            children: Some(vec![inner]),
                        },
                    ]),
                });
            } else {
                stmt = Some(inner);
            }
        }

        // Consumir separadores al final de la sentencia si los hay (sin tragarse stops)
        while self.current().tipo == "NEWLINE" || self.current().lexema == ";" {
            self.advance();
        }
        stmt
    }

    fn rb_wrap_branch_assign(var_name: &str, mut stmts: Vec<AstNode>) -> Vec<AstNode> {
        if let Some(last) = stmts.pop() {
            if last.name == "Expresión" {
                let linea = last.linea;
                stmts.push(AstNode {
                    name: format!("Asignación: {}", var_name),
                    linea,
                    children: last.children,
                });
            } else {
                stmts.push(last);
            }
        }
        stmts
    }

    fn rb_if_with_target(&mut self, is_unless: bool, target_var: Option<&str>) -> AstNode {
        let t = self.current();
        self.advance(); // if / elsif / unless
        let cond_raw = self.rb_exp();
        let cond = cond_raw.map(|c| {
            if is_unless {
                AstNode {
                    name: "Op Unaria (!)".to_string(),
                    linea: t.linea,
                    children: Some(vec![c]),
                }
            } else {
                c
            }
        });
        if self.current().lexema == "then" {
            self.advance();
        }
        let then_raw = self.rb_stmt_list(&["elsif", "else", "end"]);
        let then_body = if let Some(v) = target_var {
            Self::rb_wrap_branch_assign(v, then_raw)
        } else {
            then_raw
        };
        let mut children = vec![
            AstNode {
                name: "Condición".to_string(),
                linea: t.linea,
                children: Some(cond.into_iter().collect()),
            },
            AstNode {
                name: "Bloque THEN".to_string(),
                linea: t.linea,
                children: Some(then_body),
            },
        ];

        if self.current().lexema == "elsif" {
            let elsif_node = self.rb_if_with_target(false, target_var);
            children.push(AstNode {
                name: "Bloque ELSE".to_string(),
                linea: elsif_node.linea,
                children: Some(vec![elsif_node]),
            });
            return AstNode {
                name: "Sentencia IF".to_string(),
                linea: t.linea,
                children: Some(children),
            };
        }

        if self.current().lexema == "else" {
            let te = self.current();
            self.advance();
            let else_raw = self.rb_stmt_list(&["end"]);
            let else_body = if let Some(v) = target_var {
                Self::rb_wrap_branch_assign(v, else_raw)
            } else {
                else_raw
            };
            children.push(AstNode {
                name: "Bloque ELSE".to_string(),
                linea: te.linea,
                children: Some(else_body),
            });
        }

        if self.current().lexema == "end" {
            self.advance();
        } else {
            self.error("Se esperaba 'end' al cerrar estructura if/unless en Ruby");
            self.panic_mode = false;
        }

        AstNode {
            name: "Sentencia IF".to_string(),
            linea: t.linea,
            children: Some(children),
        }
    }

    fn rb_if(&mut self, is_unless: bool) -> AstNode {
        self.rb_if_with_target(is_unless, None)
    }

    fn rb_while(&mut self, is_until: bool) -> AstNode {
        let t = self.current();
        self.advance(); // while / until
        let cond_raw = self.rb_exp();
        let cond = cond_raw.map(|c| {
            if is_until {
                AstNode {
                    name: "Op Unaria (!)".to_string(),
                    linea: t.linea,
                    children: Some(vec![c]),
                }
            } else {
                c
            }
        });
        if self.current().lexema == "do" {
            self.advance();
        }
        let body = self.rb_stmt_list(&["end"]);
        if self.current().lexema == "end" {
            self.advance();
        } else {
            self.error("Se esperaba 'end' al cerrar bucle while/until en Ruby");
            self.panic_mode = false;
        }
        AstNode {
            name: "Bucle WHILE".to_string(),
            linea: t.linea,
            children: Some(vec![
                AstNode {
                    name: "Condición".to_string(),
                    linea: t.linea,
                    children: Some(cond.into_iter().collect()),
                },
                AstNode {
                    name: "Cuerpo".to_string(),
                    linea: t.linea,
                    children: Some(body),
                },
            ]),
        }
    }

    fn rb_for(&mut self) -> AstNode {
        let t = self.current();
        self.advance(); // for
        let var_tok = self.current();
        let var_name = if var_tok.tipo == "ID" {
            self.advance();
            var_tok.lexema
        } else {
            "_i".to_string()
        };
        if !self.match_lexema("in") {
            self.panic_mode = false;
        }

        let mut inclusive = true;
        let start_node;
        let mut end_node = AstNode {
            name: "Número: 0".to_string(),
            linea: t.linea,
            children: None,
        };

        if self.current().lexema == "[" {
            // `for n in [1, 2, 3] do ... end`
            let arr_opt = self.rb_exp();
            start_node = AstNode {
                name: "Número: 1".to_string(),
                linea: t.linea,
                children: None,
            };
            if let Some(arr) = arr_opt {
                let len = arr.children.as_ref().map(|c| c.len()).unwrap_or(0);
                end_node = AstNode {
                    name: format!("Número: {}", len.max(1)),
                    linea: t.linea,
                    children: None,
                };
            }
        } else {
            start_node = self.rb_add().unwrap_or(AstNode {
                name: "Número: 0".to_string(),
                linea: t.linea,
                children: None,
            });
            if self.current().tipo == "RANGO" {
                inclusive = self.current().lexema == "..";
                self.advance();
                if let Some(e) = self.rb_add() {
                    end_node = e;
                }
            }
        }

        if self.current().lexema == "do" {
            self.advance();
        }
        let body = self.rb_stmt_list(&["end"]);
        if self.current().lexema == "end" {
            self.advance();
        } else {
            self.error("Se esperaba 'end' al cerrar bucle for en Ruby");
            self.panic_mode = false;
        }
        self.rb_build_for_loop(t.linea, &var_name, start_node, end_node, inclusive, body)
    }

    fn rb_build_for_loop(
        &self,
        linea: usize,
        var_name: &str,
        start_node: AstNode,
        end_node: AstNode,
        inclusive: bool,
        mut body: Vec<AstNode>,
    ) -> AstNode {
        body.push(AstNode {
            name: format!("Asignación: {}", var_name),
            linea,
            children: Some(vec![AstNode {
                name: "Operación Aditiva: +".to_string(),
                linea,
                children: Some(vec![
                    AstNode {
                        name: "Izq".to_string(),
                        linea,
                        children: Some(vec![AstNode {
                            name: format!("Identificador: {}", var_name),
                            linea,
                            children: None,
                        }]),
                    },
                    AstNode {
                        name: "Der".to_string(),
                        linea,
                        children: Some(vec![AstNode {
                            name: "Número: 1".to_string(),
                            linea,
                            children: None,
                        }]),
                    },
                ]),
            }]),
        });
        let init_node = AstNode {
            name: format!("Asignación: {}", var_name),
            linea,
            children: Some(vec![start_node]),
        };
        let rel_op = if inclusive { "<=" } else { "<" };
        let while_node = AstNode {
            name: "Bucle WHILE".to_string(),
            linea,
            children: Some(vec![
                AstNode {
                    name: "Condición".to_string(),
                    linea,
                    children: Some(vec![AstNode {
                        name: format!("Operación Relacional: {}", rel_op),
                        linea,
                        children: Some(vec![
                            AstNode {
                                name: "Izq".to_string(),
                                linea,
                                children: Some(vec![AstNode {
                                    name: format!("Identificador: {}", var_name),
                                    linea,
                                    children: None,
                                }]),
                            },
                            AstNode {
                                name: "Der".to_string(),
                                linea,
                                children: Some(vec![end_node]),
                            },
                        ]),
                    }]),
                },
                AstNode {
                    name: "Cuerpo".to_string(),
                    linea,
                    children: Some(body),
                },
            ]),
        };
        AstNode {
            name: "Bucle FOR".to_string(),
            linea,
            children: Some(vec![init_node, while_node]),
        }
    }

    fn rb_parse_block(&mut self) -> (Option<String>, Vec<AstNode>) {
        let mut param_name: Option<String> = None;
        let is_brace = self.current().lexema == "{";
        let close_tok = if is_brace { "}" } else { "end" };
        if is_brace || self.current().lexema == "do" {
            self.advance();
        } else {
            return (None, Vec::new());
        }
        if self.current().lexema == "|" {
            self.advance();
            let mut params = Vec::new();
            while self.current().tipo != "EOF" && self.current().lexema != "|" && self.current().tipo != "NEWLINE" {
                if self.current().tipo == "ID" {
                    params.push(self.current().lexema);
                }
                self.advance();
            }
            if self.current().lexema == "|" {
                self.advance();
            }
            param_name = params.into_iter().next();
        }
        let body = self.rb_stmt_list(&[close_tok]);
        if self.current().lexema == close_tok {
            self.advance();
        } else {
            self.error(&format!("Se esperaba '{}' al cerrar bloque Ruby", close_tok));
            self.panic_mode = false;
        }
        (param_name, body)
    }

    fn rb_times_loop(&mut self) -> AstNode {
        let t = self.current();
        let count_val: i64 = t.lexema.parse().unwrap_or(0);
        self.advance(); // N
        self.advance(); // .
        self.advance(); // times
        let (param, body) = self.rb_parse_block();
        let var_name = param.unwrap_or_else(|| "_i".to_string());
        let start_node = AstNode {
            name: "Número: 0".to_string(),
            linea: t.linea,
            children: None,
        };
        let end_node = AstNode {
            name: format!("Número: {}", count_val),
            linea: t.linea,
            children: None,
        };
        self.rb_build_for_loop(t.linea, &var_name, start_node, end_node, false, body)
    }

    fn rb_range_each_loop(&mut self) -> AstNode {
        let t = self.current();
        self.advance(); // (
        let start_node = self.rb_add().unwrap_or(AstNode {
            name: "Número: 1".to_string(),
            linea: t.linea,
            children: None,
        });
        let inclusive = self.current().lexema != "...";
        if self.current().tipo == "RANGO" {
            self.advance();
        }
        let end_node = self.rb_add().unwrap_or(AstNode {
            name: "Número: 1".to_string(),
            linea: t.linea,
            children: None,
        });
        if self.current().lexema == ")" {
            self.advance();
        }
        if self.current().lexema == "." {
            self.advance();
        }
        if self.current().lexema == "each" {
            self.advance();
        }
        let (param, body) = self.rb_parse_block();
        let var_name = param.unwrap_or_else(|| "_n".to_string());
        self.rb_build_for_loop(t.linea, &var_name, start_node, end_node, inclusive, body)
    }

    fn rb_case(&mut self) -> AstNode {
        let t = self.current();
        self.advance(); // case
        let subject = self.rb_exp();
        self.rb_skip_seps();

        let mut branches: Vec<(usize, Option<AstNode>, Vec<AstNode>)> = Vec::new();
        while self.current().lexema == "when" {
            let wt = self.current();
            self.advance();
            let pattern = self.rb_exp();
            if self.current().lexema == "then" {
                self.advance();
            }
            let body = self.rb_stmt_list(&["when", "else", "end"]);
            branches.push((wt.linea, pattern, body));
        }

        let mut else_body = Vec::new();
        if self.current().lexema == "else" {
            self.advance();
            else_body = self.rb_stmt_list(&["end"]);
        }

        if self.current().lexema == "end" {
            self.advance();
        } else {
            self.error("Se esperaba 'end' al cerrar bloque case/when en Ruby");
            self.panic_mode = false;
        }

        let mut tail: Option<AstNode> = None;
        if !else_body.is_empty() {
            tail = Some(AstNode {
                name: "Bloque ELSE".to_string(),
                linea: t.linea,
                children: Some(else_body),
            });
        }

        for (ln, pat_opt, body) in branches.into_iter().rev() {
            let cond_node = match (subject.clone(), pat_opt) {
                (Some(subj), Some(pat)) => AstNode {
                    name: "Operación Relacional: ===".to_string(),
                    linea: ln,
                    children: Some(vec![
                        AstNode { name: "Izq".to_string(), linea: ln, children: Some(vec![pat]) },
                        AstNode { name: "Der".to_string(), linea: ln, children: Some(vec![subj]) },
                    ]),
                },
                (None, Some(pat)) => pat,
                _ => AstNode { name: "Booleano: true".to_string(), linea: ln, children: None },
            };
            let mut ch = vec![
                AstNode { name: "Condición".to_string(), linea: ln, children: Some(vec![cond_node]) },
                AstNode { name: "Bloque THEN".to_string(), linea: ln, children: Some(body) },
            ];
            if let Some(prev) = tail.take() {
                if prev.name == "Bloque ELSE" {
                    ch.push(prev);
                } else {
                    ch.push(AstNode {
                        name: "Bloque ELSE".to_string(),
                        linea: prev.linea,
                        children: Some(vec![prev]),
                    });
                }
            }
            tail = Some(AstNode {
                name: "Sentencia IF".to_string(),
                linea: ln,
                children: Some(ch),
            });
        }

        tail.unwrap_or(AstNode {
            name: "Sentencia CASE".to_string(),
            linea: t.linea,
            children: None,
        })
    }

    fn rb_def(&mut self) -> AstNode {
        let t = self.current();
        self.advance(); // def
        let fname = self.current().lexema.clone();
        self.advance();
        let mut params = Vec::new();
        if self.current().lexema == "(" {
            self.advance();
            while self.current().tipo != "EOF" && self.current().lexema != ")" && self.current().tipo != "NEWLINE" {
                if self.current().tipo == "ID" {
                    params.push(self.current().lexema.clone());
                }
                self.advance();
            }
            if self.current().lexema == ")" {
                self.advance();
            }
        } else if self.current().tipo == "ID" {
            while self.current().tipo == "ID" || self.current().lexema == "," {
                if self.current().tipo == "ID" {
                    params.push(self.current().lexema.clone());
                }
                self.advance();
            }
        }
        // Endless method syntax: `def par?(n) = n % 2 == 0`
        if self.current().lexema == "=" {
            self.advance();
            let expr = self.rb_exp();
            let mut ch = Vec::new();
            for p in params {
                ch.push(AstNode {
                    name: format!("Parámetro: {}", p),
                    linea: t.linea,
                    children: None,
                });
            }
            if let Some(e) = expr {
                ch.push(AstNode {
                    name: "Retornar".to_string(),
                    linea: t.linea,
                    children: Some(vec![e]),
                });
            }
            return AstNode {
                name: format!("Función: {}", fname),
                linea: t.linea,
                children: Some(ch),
            };
        }

        let body = self.rb_stmt_list(&["end"]);
        if self.current().lexema == "end" {
            self.advance();
        } else {
            self.error("Se esperaba 'end' al cerrar método def en Ruby");
            self.panic_mode = false;
        }
        let mut ch = Vec::new();
        for p in params {
            ch.push(AstNode {
                name: format!("Parámetro: {}", p),
                linea: t.linea,
                children: None,
            });
        }
        ch.extend(body);
        AstNode {
            name: format!("Función: {}", fname),
            linea: t.linea,
            children: Some(ch),
        }
    }

    fn rb_class(&mut self) -> AstNode {
        let t = self.current();
        self.advance(); // class / module
        let cname = self.current().lexema.clone();
        self.advance();
        let mut header_info = format!("Clase: {}", cname);
        if self.current().lexema == "<" {
            self.advance();
            let parent = self.current().lexema.clone();
            header_info = format!("Clase: {} < {}", cname, parent);
            self.advance();
        }
        let body = self.rb_stmt_list(&["end"]);
        if self.current().lexema == "end" {
            self.advance();
        } else {
            self.error("Se esperaba 'end' al cerrar clase/módulo en Ruby");
            self.panic_mode = false;
        }
        AstNode {
            name: header_info,
            linea: t.linea,
            children: Some(body),
        }
    }

    fn rb_directive(&mut self) -> AstNode {
        let t = self.current();
        self.advance();
        let mut args = Vec::new();
        while !self.rb_is_stmt_end() && self.current().lexema != "if" && self.current().lexema != "unless" {
            args.push(self.current().lexema.clone());
            self.advance();
        }
        AstNode {
            name: format!("Directiva {}: {}", t.lexema, args.join(" ")),
            linea: t.linea,
            children: None,
        }
    }

    fn rb_puts(&mut self) -> AstNode {
        let t = self.current();
        self.advance(); // puts / print
        let mut args = Vec::new();
        if self.rb_is_call_parens_before_sep() {
            self.advance(); // (
            while self.current().tipo != "EOF" && self.current().lexema != ")" && self.current().tipo != "NEWLINE" {
                if let Some(e) = self.rb_exp() {
                    args.push(e);
                } else {
                    self.advance();
                }
                if self.current().lexema == "," {
                    self.advance();
                }
            }
            if self.current().lexema == ")" {
                self.advance();
            }
        } else {
            while !self.rb_is_stmt_end() && self.current().lexema != "if" && self.current().lexema != "unless" {
                if let Some(e) = self.rb_exp() {
                    args.push(e);
                } else {
                    break;
                }
                if self.current().lexema == "," {
                    self.advance();
                } else {
                    break;
                }
            }
        }
        AstNode {
            name: "Salida (cout)".to_string(),
            linea: t.linea,
            children: Some(args),
        }
    }

    fn rb_assign(&mut self) -> AstNode {
        let t = self.current();
        self.advance(); // ID / sigil / CONSTANTE
        let op_tok = self.current();
        if op_tok.tipo != "ASIGNACION" {
            self.error("Se esperaba operador de asignación en Ruby");
            self.panic_mode = false;
        } else {
            self.advance();
        }

        // Entrada estándar: `x = gets`, `x = gets.chomp`, `x = gets.to_i`, `x = gets.to_f`, `x = gets.chomp.to_f`
        if self.current().lexema == "gets" {
            self.advance();
            let mut es_float = false;
            while self.current().lexema == "." {
                self.advance();
                if self.current().tipo == "ID" {
                    if self.current().lexema == "to_f" {
                        es_float = true;
                    }
                    self.advance();
                }
            }
            let dest_label = if es_float {
                format!("Destino (float): {}", t.lexema)
            } else {
                format!("Destino: {}", t.lexema)
            };
            return AstNode {
                name: "Entrada (cin)".to_string(),
                linea: t.linea,
                children: Some(vec![AstNode {
                    name: dest_label,
                    linea: t.linea,
                    children: None,
                }]),
            };
        }

        // Expresión `if` o `unless` asignada a variable: `estado = if nota >= 90 ... end`
        if (self.current().lexema == "if" || self.current().lexema == "unless") && op_tok.lexema == "=" {
            let is_unless = self.current().lexema == "unless";
            return self.rb_if_with_target(is_unless, Some(&t.lexema));
        }

        let exp_opt = self.rb_exp();
        if matches!(op_tok.lexema.as_str(), "+=" | "-=" | "*=" | "/=") {
            let bin_op = &op_tok.lexema[0..1];
            let node_name = if bin_op == "+" || bin_op == "-" {
                format!("Operación Aditiva: {}", bin_op)
            } else {
                format!("Operación Multiplicativa: {}", bin_op)
            };
            let der_node = exp_opt.unwrap_or(AstNode {
                name: "Número: 0".to_string(),
                linea: t.linea,
                children: None,
            });
            let desugared = AstNode {
                name: node_name,
                linea: t.linea,
                children: Some(vec![
                    AstNode {
                        name: "Izq".to_string(),
                        linea: t.linea,
                        children: Some(vec![AstNode {
                            name: format!("Identificador: {}", t.lexema),
                            linea: t.linea,
                            children: None,
                        }]),
                    },
                    AstNode {
                        name: "Der".to_string(),
                        linea: t.linea,
                        children: Some(vec![der_node]),
                    },
                ]),
            };
            return AstNode {
                name: format!("Asignación: {}", t.lexema),
                linea: t.linea,
                children: Some(vec![desugared]),
            };
        }

        AstNode {
            name: format!("Asignación: {}", t.lexema),
            linea: t.linea,
            children: Some(exp_opt.into_iter().collect()),
        }
    }

    fn rb_exp(&mut self) -> Option<AstNode> {
        self.rb_or()
    }

    fn rb_or(&mut self) -> Option<AstNode> {
        let mut izq = self.rb_and()?;
        while self.current().lexema == "||" || self.current().lexema == "or" {
            let op = self.current();
            self.advance();
            let der = self.rb_and()?;
            izq = AstNode {
                name: "Op Lógico: ||".to_string(),
                linea: op.linea,
                children: Some(vec![
                    AstNode { name: "Izq".to_string(), linea: op.linea, children: Some(vec![izq]) },
                    AstNode { name: "Der".to_string(), linea: op.linea, children: Some(vec![der]) },
                ]),
            };
        }
        Some(izq)
    }

    fn rb_and(&mut self) -> Option<AstNode> {
        let mut izq = self.rb_rel()?;
        while self.current().lexema == "&&" || self.current().lexema == "and" {
            let op = self.current();
            self.advance();
            let der = self.rb_rel()?;
            izq = AstNode {
                name: "Op Lógico: &&".to_string(),
                linea: op.linea,
                children: Some(vec![
                    AstNode { name: "Izq".to_string(), linea: op.linea, children: Some(vec![izq]) },
                    AstNode { name: "Der".to_string(), linea: op.linea, children: Some(vec![der]) },
                ]),
            };
        }
        Some(izq)
    }

    fn rb_rel(&mut self) -> Option<AstNode> {
        let mut izq = self.rb_add()?;
        if matches!(
            self.current().lexema.as_str(),
            "<" | ">" | "<=" | ">=" | "==" | "!=" | "<=>" | "==="
        ) {
            let op = self.current();
            self.advance();
            let der = self.rb_add()?;
            izq = AstNode {
                name: format!("Operación Relacional: {}", op.lexema),
                linea: op.linea,
                children: Some(vec![
                    AstNode { name: "Izq".to_string(), linea: op.linea, children: Some(vec![izq]) },
                    AstNode { name: "Der".to_string(), linea: op.linea, children: Some(vec![der]) },
                ]),
            };
        }
        Some(izq)
    }

    fn rb_add(&mut self) -> Option<AstNode> {
        let mut izq = self.rb_mul()?;
        while matches!(self.current().lexema.as_str(), "+" | "-" | "<<") {
            let op = self.current();
            self.advance();
            let der = self.rb_mul()?;
            let label = if op.lexema == "<<" {
                "Operación Append (<<)".to_string()
            } else {
                format!("Operación Aditiva: {}", op.lexema)
            };
            izq = AstNode {
                name: label,
                linea: op.linea,
                children: Some(vec![
                    AstNode { name: "Izq".to_string(), linea: op.linea, children: Some(vec![izq]) },
                    AstNode { name: "Der".to_string(), linea: op.linea, children: Some(vec![der]) },
                ]),
            };
        }
        Some(izq)
    }

    fn rb_mul(&mut self) -> Option<AstNode> {
        let mut izq = self.rb_pow()?;
        while matches!(self.current().lexema.as_str(), "*" | "/" | "%") {
            let op = self.current();
            self.advance();
            let der = self.rb_pow()?;
            izq = AstNode {
                name: format!("Operación Multiplicativa: {}", op.lexema),
                linea: op.linea,
                children: Some(vec![
                    AstNode { name: "Izq".to_string(), linea: op.linea, children: Some(vec![izq]) },
                    AstNode { name: "Der".to_string(), linea: op.linea, children: Some(vec![der]) },
                ]),
            };
        }
        Some(izq)
    }

    fn rb_pow(&mut self) -> Option<AstNode> {
        let izq = self.rb_unary()?;
        if self.current().lexema == "**" {
            let op = self.current();
            self.advance();
            let der = self.rb_pow()?;
            return Some(AstNode {
                name: "Potencia (^)".to_string(),
                linea: op.linea,
                children: Some(vec![
                    AstNode { name: "Base".to_string(), linea: op.linea, children: Some(vec![izq]) },
                    AstNode { name: "Exponente".to_string(), linea: op.linea, children: Some(vec![der]) },
                ]),
            });
        }
        Some(izq)
    }

    fn rb_unary(&mut self) -> Option<AstNode> {
        let t = self.current();
        if t.lexema == "-" || t.lexema == "!" || t.lexema == "not" {
            let op_sym = if t.lexema == "not" { "!" } else { t.lexema.as_str() };
            self.advance();
            let sub = self.rb_unary()?;
            return Some(AstNode {
                name: format!("Op Unaria ({})", op_sym),
                linea: t.linea,
                children: Some(vec![sub]),
            });
        }
        self.rb_postfix()
    }

    fn rb_postfix(&mut self) -> Option<AstNode> {
        let mut node = self.rb_atom()?;
        while self.current().lexema == "." || self.current().lexema == "[" {
            if self.current().lexema == "." {
                self.advance(); // .
                let m = self.current();
                if matches!(m.tipo.as_str(), "ID" | "RESERVADA") {
                    self.advance();
                    let mut args = vec![node];
                    if self.current().lexema == "(" {
                        self.advance();
                        while self.current().tipo != "EOF" && self.current().lexema != ")" && self.current().tipo != "NEWLINE" {
                            if let Some(a) = self.rb_exp() {
                                args.push(a);
                            } else {
                                self.advance();
                            }
                            if self.current().lexema == "," {
                                self.advance();
                            }
                        }
                        if self.current().lexema == ")" {
                            self.advance();
                        }
                    }
                    if self.current().lexema == "{" || self.current().lexema == "do" {
                        let (param_opt, block_body) = self.rb_parse_block();
                        if let Some(p) = param_opt {
                            args.push(AstNode {
                                name: format!("Parámetro: {}", p),
                                linea: m.linea,
                                children: None,
                            });
                        }
                        args.extend(block_body);
                    }
                    node = AstNode {
                        name: format!("Método (.{})", m.lexema),
                        linea: m.linea,
                        children: Some(args),
                    };
                } else {
                    break;
                }
            } else {
                // Acceso indexado `arr[i]`
                let bt = self.current();
                self.advance();
                let idx_opt = self.rb_exp();
                if self.current().lexema == "]" {
                    self.advance();
                }
                let mut ch = vec![node];
                if let Some(idx_node) = idx_opt {
                    ch.push(idx_node);
                }
                node = AstNode {
                    name: "Acceso Índice []".to_string(),
                    linea: bt.linea,
                    children: Some(ch),
                };
            }
        }
        Some(node)
    }

    fn rb_atom(&mut self) -> Option<AstNode> {
        let t = self.current();
        if t.lexema == "(" {
            self.advance();
            let first = self.rb_exp();
            if self.current().tipo == "RANGO" {
                let r_tok = self.current();
                self.advance();
                let end_e = self.rb_add();
                if self.current().lexema == ")" {
                    self.advance();
                }
                let mut ch = Vec::new();
                if let Some(s) = first { ch.push(s); }
                if let Some(e) = end_e { ch.push(e); }
                return Some(AstNode {
                    name: format!("Rango ({})", r_tok.lexema),
                    linea: r_tok.linea,
                    children: Some(ch),
                });
            }
            if self.current().lexema == ")" {
                self.advance();
            } else {
                self.error("Se esperaba ')' en expresión Ruby");
                self.panic_mode = false;
            }
            Some(AstNode {
                name: "Agrupación ( )".to_string(),
                linea: t.linea,
                children: Some(first.into_iter().collect()),
            })
        } else if t.lexema == "[" {
            self.advance();
            let mut elems = Vec::new();
            while self.current().tipo != "EOF" && self.current().lexema != "]" && self.current().tipo != "NEWLINE" {
                if let Some(e) = self.rb_exp() {
                    elems.push(e);
                } else {
                    self.advance();
                }
                if self.current().lexema == "," {
                    self.advance();
                }
            }
            if self.current().lexema == "]" {
                self.advance();
            }
            Some(AstNode {
                name: "Arreglo [ ]".to_string(),
                linea: t.linea,
                children: Some(elems),
            })
        } else if t.lexema == "{" {
            self.advance();
            let mut entries = Vec::new();
            while self.current().tipo != "EOF" && self.current().lexema != "}" {
                if let Some(e) = self.rb_exp() {
                    if self.current().lexema == ":" || self.current().lexema == "=>" {
                        self.advance();
                        if let Some(val) = self.rb_exp() {
                            entries.push(AstNode {
                                name: "Par Hash".to_string(),
                                linea: e.linea,
                                children: Some(vec![e, val]),
                            });
                        }
                    } else {
                        entries.push(e);
                    }
                } else {
                    self.advance();
                }
                if self.current().lexema == "," {
                    self.advance();
                }
            }
            if self.current().lexema == "}" {
                self.advance();
            }
            Some(AstNode {
                name: "Hash { }".to_string(),
                linea: t.linea,
                children: Some(entries),
            })
        } else if t.tipo == "NUM_ENTERO" || t.tipo == "NUM_REAL" {
            self.advance();
            Some(AstNode {
                name: format!("Número: {}", t.lexema),
                linea: t.linea,
                children: None,
            })
        } else if t.lexema == "true" || t.lexema == "false" {
            self.advance();
            Some(AstNode {
                name: format!("Booleano: {}", t.lexema),
                linea: t.linea,
                children: None,
            })
        } else if t.lexema == "nil" {
            self.advance();
            Some(AstNode {
                name: "Nil: nil".to_string(),
                linea: t.linea,
                children: None,
            })
        } else if t.lexema == "super" {
            self.advance();
            let mut args = Vec::new();
            if self.current().lexema == "(" {
                self.advance();
                while self.current().tipo != "EOF" && self.current().lexema != ")" && self.current().tipo != "NEWLINE" {
                    if let Some(a) = self.rb_exp() {
                        args.push(a);
                    } else {
                        self.advance();
                    }
                    if self.current().lexema == "," {
                        self.advance();
                    }
                }
                if self.current().lexema == ")" {
                    self.advance();
                }
            }
            Some(AstNode {
                name: "Llamada: super".to_string(),
                linea: t.linea,
                children: if args.is_empty() { None } else { Some(args) },
            })
        } else if t.tipo == "CADENA" {
            self.advance();
            Some(AstNode {
                name: format!("Cadena: {}", t.lexema),
                linea: t.linea,
                children: None,
            })
        } else if t.tipo == "SIMBOLO_RUBY" {
            self.advance();
            Some(AstNode {
                name: format!("Símbolo: {}", t.lexema),
                linea: t.linea,
                children: None,
            })
        } else if matches!(
            t.tipo.as_str(),
            "ID" | "SIGIL_INSTANCIA" | "SIGIL_CLASE" | "SIGIL_GLOBAL" | "CONSTANTE"
        ) {
            self.advance();
            // Llamada a función `fname(a, b)`
            if self.current().lexema == "(" {
                self.advance();
                let mut args = Vec::new();
                while self.current().tipo != "EOF" && self.current().lexema != ")" && self.current().tipo != "NEWLINE" {
                    if let Some(a) = self.rb_exp() {
                        args.push(a);
                    } else {
                        self.advance();
                    }
                    if self.current().lexema == "," {
                        self.advance();
                    }
                }
                if self.current().lexema == ")" {
                    self.advance();
                }
                return Some(AstNode {
                    name: format!("Llamada: {}", t.lexema),
                    linea: t.linea,
                    children: if args.is_empty() { None } else { Some(args) },
                });
            }
            Some(AstNode {
                name: format!("Identificador: {}", t.lexema),
                linea: t.linea,
                children: None,
            })
        } else {
            self.error(&format!("Token inesperado en expresión Ruby: '{}'", t.lexema));
            self.advance();
            None
        }
    }

    // =========================================================================
    // PARSER HTML (Árbol DOM)
    // =========================================================================

    fn programa_html(&mut self) -> AstNode {
        let linea = self.current().linea;
        let mut stack: Vec<(String, usize, Vec<AstNode>)> = vec![("Documento HTML".to_string(), linea, Vec::new())];
        let void_tags = ["br", "hr", "img", "input", "meta", "link", "source", "area", "base", "col", "embed", "param", "track", "wbr"];

        while self.current().tipo != "EOF" {
            let t = self.current();
            self.advance();
            if t.tipo == "DOCTYPE" {
                stack.last_mut().unwrap().2.push(AstNode {
                    name: format!("DOCTYPE: {}", t.lexema),
                    linea: t.linea,
                    children: None,
                });
            } else if t.tipo == "TEXT" {
                stack.last_mut().unwrap().2.push(AstNode {
                    name: format!("Texto: {}", t.lexema),
                    linea: t.linea,
                    children: None,
                });
            } else if t.tipo == "TAG_SELF" {
                let tag_name = t.lexema.trim_start_matches('<').split(|c: char| c.is_whitespace() || c == '/' || c == '>').next().unwrap_or("tag").to_lowercase();
                stack.last_mut().unwrap().2.push(AstNode {
                    name: format!("Elemento <{} />", tag_name),
                    linea: t.linea,
                    children: None,
                });
            } else if t.tipo == "TAG_OPEN" {
                let tag_name = t.lexema.trim_start_matches('<').split(|c: char| c.is_whitespace() || c == '>').next().unwrap_or("tag").to_lowercase();
                if void_tags.contains(&tag_name.as_str()) {
                    stack.last_mut().unwrap().2.push(AstNode {
                        name: format!("Elemento <{}>", tag_name),
                        linea: t.linea,
                        children: None,
                    });
                } else {
                    stack.push((tag_name, t.linea, Vec::new()));
                }
            } else if t.tipo == "TAG_CLOSE" {
                let close_name = t.lexema.trim_start_matches("</").trim_end_matches('>').trim().to_lowercase();
                if stack.len() > 1 && stack.last().unwrap().0 == close_name {
                    let (tag, ln, ch) = stack.pop().unwrap();
                    stack.last_mut().unwrap().2.push(AstNode {
                        name: format!("Elemento <{}>", tag),
                        linea: ln,
                        children: Some(ch),
                    });
                } else {
                    self.errores.push(ParserError {
                        linea: t.linea,
                        col: t.col,
                        tipo: "ERROR_SINTÁCTICO".to_string(),
                        lexema: t.lexema,
                        msg: format!("Etiqueta de cierre '</{}>' no coincide con etiqueta abierta", close_name),
                    });
                }
            }
        }

        while stack.len() > 1 {
            let (tag, ln, ch) = stack.pop().unwrap();
            self.errores.push(ParserError {
                linea: ln,
                col: 1,
                tipo: "ERROR_SINTÁCTICO".to_string(),
                lexema: format!("<{}>", tag),
                msg: format!("Etiqueta '<{}>' sin cerrar", tag),
            });
            stack.last_mut().unwrap().2.push(AstNode {
                name: format!("Elemento <{}> (sin cerrar)", tag),
                linea: ln,
                children: Some(ch),
            });
        }

        let (root_name, root_ln, root_ch) = stack.pop().unwrap();
        AstNode {
            name: root_name,
            linea: root_ln,
            children: Some(root_ch),
        }
    }
}
