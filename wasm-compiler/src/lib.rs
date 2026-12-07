use wasm_bindgen::prelude::*;
use serde_wasm_bindgen;

pub mod lang;
pub mod lexer;
pub mod parser;
pub mod semantic;
pub mod symbols;
pub mod intermediate;
pub mod codegen_tm;
pub mod optimizer;

use lang::Lenguaje;

#[wasm_bindgen]
pub fn analizar_lexico(codigo: &str) -> JsValue {
    analizar_lexico_lang(codigo, "c")
}

#[wasm_bindgen]
pub fn analizar_lexico_lang(codigo: &str, lenguaje: &str) -> JsValue {
    let l = Lenguaje::from_str(lenguaje);
    let result = lexer::analizar_con_lenguaje(codigo, l);
    serde_wasm_bindgen::to_value(&result).unwrap()
}

#[wasm_bindgen]
pub fn analizar_sintactico(codigo: &str) -> JsValue {
    analizar_sintactico_lang(codigo, "c")
}

#[wasm_bindgen]
pub fn analizar_sintactico_lang(codigo: &str, lenguaje: &str) -> JsValue {
    let l = Lenguaje::from_str(lenguaje);
    let result_lexer = lexer::analizar_con_lenguaje(codigo, l);
    let mut p = parser::Parser::new(result_lexer.tokens);
    let result_parser = p.parse_con_lenguaje(l);
    serde_wasm_bindgen::to_value(&result_parser).unwrap()
}

#[wasm_bindgen]
pub fn analizar_semantico(codigo: &str) -> JsValue {
    analizar_semantico_lang(codigo, "c")
}

#[wasm_bindgen]
pub fn analizar_semantico_lang(codigo: &str, lenguaje: &str) -> JsValue {
    let l = Lenguaje::from_str(lenguaje);
    let result_lexer = lexer::analizar_con_lenguaje(codigo, l);
    let mut p = parser::Parser::new(result_lexer.tokens);
    let result_parser = p.parse_con_lenguaje(l);
    let result = semantic::analizar_con_ast_lenguaje(codigo, result_parser.tree.as_ref(), l);
    serde_wasm_bindgen::to_value(&result).unwrap()
}

#[wasm_bindgen]
pub fn generar_simbolos(codigo: &str) -> JsValue {
    generar_simbolos_lang(codigo, "c")
}

#[wasm_bindgen]
pub fn generar_simbolos_lang(codigo: &str, lenguaje: &str) -> JsValue {
    let l = Lenguaje::from_str(lenguaje);
    let result_lexer = lexer::analizar_con_lenguaje(codigo, l);
    let mut p = parser::Parser::new(result_lexer.tokens);
    let result_parser = p.parse_con_lenguaje(l);
    let result = symbols::generar_con_ast_lenguaje(codigo, result_parser.tree.as_ref(), l);
    serde_wasm_bindgen::to_value(&result).unwrap()
}

#[wasm_bindgen]
pub fn generar_intermedio(codigo: &str) -> String {
    generar_intermedio_lang(codigo, "c")
}

#[wasm_bindgen]
pub fn generar_intermedio_lang(codigo: &str, lenguaje: &str) -> String {
    let l = Lenguaje::from_str(lenguaje);
    intermediate::generar_con_lenguaje(codigo, l)
}

#[wasm_bindgen]
pub fn generar_intermedio_avanzado(codigo: &str, lenguaje: &str) -> JsValue {
    let l = Lenguaje::from_str(lenguaje);
    let rep = intermediate::generar_avanzado(codigo, l);
    serde_wasm_bindgen::to_value(&rep).unwrap()
}

#[wasm_bindgen]
pub fn optimizar_codigo(codigo: &str, lenguaje: &str) -> JsValue {
    let l = Lenguaje::from_str(lenguaje);
    let tac = intermediate::generar_con_lenguaje(codigo, l);
    let rep = optimizer::optimizar_tac(&tac);
    serde_wasm_bindgen::to_value(&rep).unwrap()
}

#[wasm_bindgen]
pub fn generar_codigo_tm(codigo: &str, lenguaje: &str) -> JsValue {
    let l = Lenguaje::from_str(lenguaje);
    let res = codegen_tm::generar_tm(codigo, l);
    serde_wasm_bindgen::to_value(&res).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_semantica_txt() {
        let code = include_str!("../../workspace/TestSemantica.txt");
        let lex_res = lexer::analizar(code);
        assert!(lex_res.errores.is_empty(), "Lexer should have no errors");

        let mut parser = parser::Parser::new(lex_res.tokens);
        let parse_res = parser.parse();
        assert!(parse_res.success, "Parser should succeed");

        let sem_res = semantic::analizar_con_ast(code, parse_res.tree.as_ref());
        assert!(!sem_res.errores.is_empty(), "TestSemantica.txt tiene errores semánticos esperados");

        let inter_res = intermediate::generar(code);
        assert!(inter_res.contains("if_false"));
        assert!(inter_res.contains("goto"));
        assert!(inter_res.contains("t1"));
    }

    #[test]
    fn test_lexico_txt() {
        let code = include_str!("../../workspace/testLexico.txt");
        let lex_res = lexer::analizar(code);
        assert!(!lex_res.tokens.is_empty());
    }

    #[test]
    fn test_prueba_sintactico_modif() {
        let code = include_str!("../../pruebaSintacticoModif.txt");
        let lex_res = lexer::analizar(code);
        let mut parser = parser::Parser::new(lex_res.tokens);
        let parse_res = parser.parse();
        let _sem_res = semantic::analizar_con_ast(code, parse_res.tree.as_ref());
    }

    #[test]
    fn test_tiny_factorial_y_compiladores2() {
        let factorial = r#"{ Sample program in TINY language - computes factorial }
read x; { input an integer }
if 0 < x then { don't compute if x <= 0 }
  fact := 1;
  repeat
    fact := fact * x;
    x := x - 1
  until x = 0;
  write fact  { output factorial of x }
end"#;
        let lex = lexer::analizar_con_lenguaje(factorial, Lenguaje::Tiny);
        assert!(lex.errores.is_empty(), "Factorial lexer errors: {:?}", lex.errores);
        let mut p = parser::Parser::new(lex.tokens);
        let parse = p.parse_con_lenguaje(Lenguaje::Tiny);
        assert!(parse.success, "Factorial parser errors: {:?}", parse.errores);
        let sem = semantic::analizar_con_ast_lenguaje(factorial, parse.tree.as_ref(), Lenguaje::Tiny);
        assert!(sem.success, "Factorial semantic errors: {:?}", sem.errores);

        let sym = symbols::generar_con_ast_lenguaje(factorial, parse.tree.as_ref(), Lenguaje::Tiny);
        assert!(sym.simbolos.iter().any(|s| s.identificador == "x" && s.location.is_some()));
        assert!(sym.simbolos.iter().any(|s| s.identificador == "fact" && s.location.is_some()));

        let inter = intermediate::generar_avanzado(factorial, Lenguaje::Tiny);
        assert!(inter.success);
        assert!(!inter.cuadruplos.is_empty());
        assert!(!inter.codigo_p.is_empty());
        assert!(!inter.backpatching.eventos.is_empty());

        let opt = optimizer::optimizar_tac(&inter.tac);
        assert!(!opt.bloques_basicos.is_empty());

        let tm = codegen_tm::generar_tm(factorial, Lenguaje::Tiny);
        assert!(tm.success);
        assert!(tm.codigo_tm.contains("HALT"));

        let comp2 = r#"{ Programa didactico de Compiladores II }
read expo;
read examen;
calif := (expo * 3) + (examen * 7);
if 69 < calif then
  felicidad := 1;
  dias := 0;
  repeat
    felicidad := felicidad * 2;
    dias := dias + 1
  until dias = 3;
  write felicidad
else
  repasos := 10 - expo;
  write repasos
end"#;
        let lex2 = lexer::analizar_con_lenguaje(comp2, Lenguaje::Tiny);
        assert!(lex2.errores.is_empty());
        let mut p2 = parser::Parser::new(lex2.tokens);
        let parse2 = p2.parse_con_lenguaje(Lenguaje::Tiny);
        assert!(parse2.success, "compiladores2 parser errors: {:?}", parse2.errores);
        let sem2 = semantic::analizar_con_ast_lenguaje(comp2, parse2.tree.as_ref(), Lenguaje::Tiny);
        assert!(sem2.success, "compiladores2 semantic errors: {:?}", sem2.errores);
    }

    #[test]
    fn test_tiny_rubrica_valido_y_errores() {
        let valido = r#"{ PROGRAMA VALIDO QUE DEMUESTRA TODAS LAS REGLAS DE LA RUBRICA }
read total;
pasos := 0;
if 0 < total then
  total := total + total;
  repeat
    pasos := pasos + 1
  until pasos = 3
end;
write total"#;
        let lex = lexer::analizar_con_lenguaje(valido, Lenguaje::Tiny);
        let mut p = parser::Parser::new(lex.tokens);
        let parse = p.parse_con_lenguaje(Lenguaje::Tiny);
        assert!(parse.success);
        let sem = semantic::analizar_con_ast_lenguaje(valido, parse.tree.as_ref(), Lenguaje::Tiny);
        assert!(sem.success, "rubrica_valido should have 0 semantic errors: {:?}", sem.errores);

        let errores = r#"{ PRUEBA DE LOS 5 ERRORES SEMANTICOS DE LA RUBRICA }
read x;
x := 1 < 2;
if 100 then
  x := 1
end;
write 5 = 5;
x := 10 + (1 < 2);
repeat
  x := x + 1
until 0"#;
        let lex_e = lexer::analizar_con_lenguaje(errores, Lenguaje::Tiny);
        let mut p_e = parser::Parser::new(lex_e.tokens);
        let parse_e = p_e.parse_con_lenguaje(Lenguaje::Tiny);
        assert!(parse_e.success);
        let sem_e = semantic::analizar_con_ast_lenguaje(errores, parse_e.tree.as_ref(), Lenguaje::Tiny);
        assert!(!sem_e.success);
        assert_eq!(sem_e.errores.len(), 5, "Debe detectar los 5 errores de rubrica_errores.tny");
    }

    #[test]
    fn test_c_estandar_python_y_html() {
        let c_code = r#"
        int main() {
            int x, y;
            scanf("%d", &x);
            y = (x + 1) * 2;
            if (y > 5) {
                printf("%d", y);
            } else {
                printf("%d", 0);
            }
            return 0;
        }
        "#;
        let lex_c = lexer::analizar_con_lenguaje(c_code, Lenguaje::C);
        assert!(lex_c.errores.is_empty());
        let mut p_c = parser::Parser::new(lex_c.tokens);
        let parse_c = p_c.parse_con_lenguaje(Lenguaje::C);
        assert!(parse_c.success, "C errors: {:?}", parse_c.errores);
        let tm_c = codegen_tm::generar_tm(c_code, Lenguaje::C);
        assert!(tm_c.success);

        let py_code = "x = int(input())\nif x > 0:\n    y = x * 2\n    print(y)\n";
        let lex_py = lexer::analizar_con_lenguaje(py_code, Lenguaje::Python);
        assert!(lex_py.errores.is_empty(), "Py lex errors: {:?}", lex_py.errores);
        let mut p_py = parser::Parser::new(lex_py.tokens);
        let parse_py = p_py.parse_con_lenguaje(Lenguaje::Python);
        assert!(parse_py.success, "Py parse errors: {:?}", parse_py.errores);
        let tm_py = codegen_tm::generar_tm(py_code, Lenguaje::Python);
        assert!(tm_py.success);

        let html_code = "<!DOCTYPE html><html><body><h1>Hola</h1><p>Mundo</p></body></html>";
        let lex_h = lexer::analizar_con_lenguaje(html_code, Lenguaje::Html);
        assert!(lex_h.errores.is_empty());
        let mut p_h = parser::Parser::new(lex_h.tokens);
        let parse_h = p_h.parse_con_lenguaje(Lenguaje::Html);
        assert!(parse_h.success, "HTML parse errors: {:?}", parse_h.errores);
    }

    #[test]
    fn test_ruby_completo() {
        let rb = "n = gets.to_i\nfact = 1\ni = 1\nwhile i <= n\n  fact = fact * i\n  i += 1\nend\nputs fact\n";
        let lex = lexer::analizar_con_lenguaje(rb, Lenguaje::Ruby);
        assert!(lex.errores.is_empty(), "Ruby lex: {:?}", lex.errores);
        let mut p = parser::Parser::new(lex.tokens);
        let parse = p.parse_con_lenguaje(Lenguaje::Ruby);
        assert!(parse.success, "Ruby parse: {:?}", parse.errores);
        let sem = semantic::analizar_con_ast_lenguaje(rb, parse.tree.as_ref(), Lenguaje::Ruby);
        assert!(sem.success, "Ruby sem: {:?}", sem.errores);
        let inter = intermediate::generar_avanzado(rb, Lenguaje::Ruby);
        assert!(inter.success);
        assert!(!inter.tac.is_empty());
        let opt = optimizer::optimizar_tac(&inter.tac);
        assert!(!opt.bloques_basicos.is_empty());
        let tm = codegen_tm::generar_tm(rb, Lenguaje::Ruby);
        assert!(tm.success);
        assert!(tm.codigo_tm.contains("HALT"));

        let bad = "x = \"Ruby\" + 5\nputs y\n";
        let lex = lexer::analizar_con_lenguaje(bad, Lenguaje::Ruby);
        let mut p = parser::Parser::new(lex.tokens);
        let parse = p.parse_con_lenguaje(Lenguaje::Ruby);
        let sem = semantic::analizar_con_ast_lenguaje(bad, parse.tree.as_ref(), Lenguaje::Ruby);
        assert!(!sem.success);
    }
}
