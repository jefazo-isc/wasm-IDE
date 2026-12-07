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

    #[test]
    fn test_float_semantica_reglas_louden() {
        // Caso válido: coerción int -> float, casts explícitos, double/real, cin invalida 0, unarios
        let valido = r#"
        main {
            int n, i;
            float a, b;
            double d;
            real r;
            bool ok;
            n = 0;
            cin >> n;
            a = 5 / 4;
            b = 5.0 / 4;
            d = (float)n + 1.5;
            r = float(n) * 2.0;
            i = (int)b;
            b = -1.0;
            a++;
            ok = !(b > 0.0);
            if (ok && a >= 1) {
                cout << b;
            }
        }
        "#;
        let lex = lexer::analizar_con_lenguaje(valido, Lenguaje::C);
        assert!(lex.errores.is_empty(), "Lexer errors: {:?}", lex.errores);
        let mut p = parser::Parser::new(lex.tokens);
        let parse = p.parse_con_lenguaje(Lenguaje::C);
        assert!(parse.success, "Parser errors: {:?}", parse.errores);
        let sem = semantic::analizar_con_ast_lenguaje(valido, parse.tree.as_ref(), Lenguaje::C);
        assert!(sem.success, "Semantic errors inesperados: {:?}", sem.errores);

        // El árbol anotado debe contener el nodo explícito de coerción implícita (Louden 6.4.5)
        let tree_dbg = format!("{:?}", sem.annotated_tree);
        assert!(tree_dbg.contains("Coerción implícita (int → float)"));
        assert!(tree_dbg.contains("Conversión explícita"));

        // Tabla de símbolos con tamaños y offsets (Unidad III)
        let sym = symbols::generar_con_ast_lenguaje(valido, parse.tree.as_ref(), Lenguaje::C);
        let s_a = sym.simbolos.iter().find(|s| s.identificador == "a").unwrap();
        assert_eq!(s_a.tamano_bytes, Some(4));
        let s_d = sym.simbolos.iter().find(|s| s.identificador == "d").unwrap();
        assert_eq!(s_d.tamano_bytes, Some(8));
        let s_ok = sym.simbolos.iter().find(|s| s.identificador == "ok").unwrap();
        assert_eq!(s_ok.tamano_bytes, Some(1));

        // Casos de error semántico: int = float implícito, float % int, división por 0.0, condición no booleana
        let invalido = r#"
        main {
            int i;
            float f;
            f = 3.5;
            i = f;
            f = f % 2;
            f = 1.0 / 0.0;
            if (f) {
                cout << f;
            }
        }
        "#;
        let lex_bad = lexer::analizar_con_lenguaje(invalido, Lenguaje::C);
        let mut p_bad = parser::Parser::new(lex_bad.tokens);
        let parse_bad = p_bad.parse_con_lenguaje(Lenguaje::C);
        assert!(parse_bad.success);
        let sem_bad = semantic::analizar_con_ast_lenguaje(invalido, parse_bad.tree.as_ref(), Lenguaje::C);
        assert!(!sem_bad.success);
        assert!(sem_bad.errores.len() >= 4, "Esperaba >=4 errores, obtuvo: {:?}", sem_bad.errores);
    }

    #[test]
    fn test_float_codigo_intermedio_y_optimizacion() {
        let code = r#"
        main {
            int n;
            float res, k;
            cin >> n;
            k = 25.0 * 1.10;
            res = (1.0 / n) + k;
            if (res >= 2) {
                cout << res;
            }
        }
        "#;
        let inter = intermediate::generar_avanzado(code, Lenguaje::C);
        assert!(inter.success);
        assert!(inter.tac.contains("int_to_float"), "TAC debe emitir int_to_float:\n{}", inter.tac);
        assert!(inter.cuadruplos.iter().any(|q| q.op == "int_to_float"));
        assert!(inter.triplos.iter().any(|t| t.op == "int_to_float"));
        assert!(inter.polaca.iter().any(|p| p.contains("int_to_float")));
        assert!(inter.codigo_p.iter().any(|p| p == "flt"), "P-Code debe emitir flt: {:?}", inter.codigo_p);
        assert!(inter.codigo_p.iter().any(|p| p == "mpr"), "P-Code debe emitir mpr: {:?}", inter.codigo_p);
        assert!(inter.codigo_p.iter().any(|p| p == "dvr"), "P-Code debe emitir dvr: {:?}", inter.codigo_p);
        assert!(inter.codigo_p.iter().any(|p| p == "adr"), "P-Code debe emitir adr: {:?}", inter.codigo_p);
        assert!(inter.codigo_p.iter().any(|p| p == "wrr"), "P-Code debe emitir wrr: {:?}", inter.codigo_p);
        assert!(inter.corto_circuito.iter().any(|s| s.contains(">=")));
        assert!(inter.backpatching.instrucciones.iter().any(|s| s.contains(">=")));

        let opt = optimizer::optimizar_tac(&inter.tac);
        assert!(opt.success);
        assert!(
            opt.tac_optimizado.contains("27.5"),
            "Optimizador debe plegar 25.0 * 1.10 -> 27.5:\n{}",
            opt.tac_optimizado
        );
    }

    #[test]
    fn test_grupo6_todos_los_ejercicios_compilacion_completa() {
        // Ejercicio 1: Segundos en días
        let ej1 = r#"
        main {
            int dias, segundos;
            cin >> dias;
            segundos = dias * 86400;
            cout << segundos;
        }
        "#;
        // Ejercicio 2: Calificación >= 8 (con float y cadenas)
        let ej2 = r#"
        main {
            float calif;
            cin >> calif;
            if (calif >= 8.0) {
                cout << "aprobado=1";
            } else {
                cout << "reprobado=0";
            }
        }
        "#;
        // Ejercicio 3: Hospital (+10% edad 14..22, else if)
        let ej3 = r#"
        main {
            int tipo, edad, dias;
            float costo = 0.0;
            cin >> tipo >> edad >> dias;
            if (tipo == 1) {
                costo = dias * 25;
            } else if (tipo == 2) {
                costo = dias * 16;
            } else if (tipo == 3) {
                costo = dias * 20;
            } else if (tipo == 4) {
                costo = dias * 32;
            }
            if (edad >= 14 && edad <= 22) {
                costo = costo * 1.10;
            }
            cout << costo;
        }
        "#;
        // Ejercicio 4: Serie armónica alternante 1 - 1/2 + 1/3 - 1/4 + ... ± 1/N
        let ej4 = r#"
        main {
            int n, i;
            float suma = 0.0;
            float termino;
            cin >> n;
            for (i = 1; i <= n; i++) {
                termino = 1.0 / i;
                if (i % 2 == 0) {
                    suma -= termino;
                } else {
                    suma += termino;
                }
            }
            cout << suma;
        }
        "#;
        // Ejercicio 5: N fábricas x 12 meses reales
        let ej5 = r#"
        main {
            int n, i, j, clave, mejor_clave;
            float mes, total_anual, max_prod;
            cin >> n;
            max_prod = -1.0;
            mejor_clave = 0;
            i = 1;
            while (i <= n) {
                cin >> clave;
                total_anual = 0.0;
                j = 1;
                while (j <= 12) {
                    cin >> mes;
                    total_anual = total_anual + mes;
                    if (j == 7 && mes > 3000000.0) {
                        cout << clave;
                    }
                    j++;
                }
                cout << total_anual;
                if (total_anual > max_prod) {
                    max_prod = total_anual;
                    mejor_clave = clave;
                }
                i++;
            }
            cout << mejor_clave;
            cout << max_prod;
        }
        "#;

        for (idx, code) in [ej1, ej2, ej3, ej4, ej5].iter().enumerate() {
            let lex = lexer::analizar_con_lenguaje(code, Lenguaje::C);
            assert!(lex.errores.is_empty(), "Ej{} lex errors: {:?}", idx + 1, lex.errores);
            let mut p = parser::Parser::new(lex.tokens);
            let parse = p.parse_con_lenguaje(Lenguaje::C);
            assert!(parse.success, "Ej{} parse errors: {:?}", idx + 1, parse.errores);
            let sem = semantic::analizar_con_ast_lenguaje(code, parse.tree.as_ref(), Lenguaje::C);
            assert!(sem.success, "Ej{} semantic errors: {:?}", idx + 1, sem.errores);
            let tm = codegen_tm::generar_tm(code, Lenguaje::C);
            assert!(tm.success, "Ej{} TM failed", idx + 1);
            assert!(tm.codigo_tm.contains("HALT"));
        }

        // Ej1 es puro int: no debe usar instrucciones float
        let tm1 = codegen_tm::generar_tm(ej1, Lenguaje::C);
        assert!(!tm1.codigo_tm.contains("LDCF"));
        assert!(!tm1.codigo_tm.contains("OUTF"));

        // Ej2 usa INF, LDCF, FSUB, OUTS, .STR
        let tm2 = codegen_tm::generar_tm(ej2, Lenguaje::C);
        assert!(tm2.codigo_tm.contains("INF"));
        assert!(tm2.codigo_tm.contains("LDCF"));
        assert!(tm2.codigo_tm.contains("OUTS"));
        assert!(tm2.codigo_tm.contains(".STR 0 \"aprobado=1\""));

        // Ej3 usa ITOF, FMUL, OUTF
        let tm3 = codegen_tm::generar_tm(ej3, Lenguaje::C);
        assert!(tm3.codigo_tm.contains("ITOF"));
        assert!(tm3.codigo_tm.contains("FMUL"));
        assert!(tm3.codigo_tm.contains("OUTF"));

        // Ej4 usa FDIV, FADD, FSUB, OUTF
        let tm4 = codegen_tm::generar_tm(ej4, Lenguaje::C);
        assert!(tm4.codigo_tm.contains("FDIV"));
        assert!(tm4.codigo_tm.contains("FADD"));
        assert!(tm4.codigo_tm.contains("FSUB"));
        assert!(tm4.codigo_tm.contains("OUTF"));

        // Ej5 usa INF, LDCF 3000000.0, FADD, FSUB, OUTF
        let tm5 = codegen_tm::generar_tm(ej5, Lenguaje::C);
        assert!(tm5.codigo_tm.contains("INF"));
        assert!(tm5.codigo_tm.contains("3000000.0"));
        assert!(tm5.codigo_tm.contains("FADD"));
        assert!(tm5.codigo_tm.contains("OUTF"));
    }

    #[test]
    fn test_float_multilenguaje_tiny_python_ruby() {
        // TINY con float
        let tny = "read dias;\ncosto := dias * 25;\ncosto := costo * 1.10;\nwrite costo";
        let lex = lexer::analizar_con_lenguaje(tny, Lenguaje::Tiny);
        assert!(lex.errores.is_empty(), "TINY float lex: {:?}", lex.errores);
        let mut p = parser::Parser::new(lex.tokens);
        let parse = p.parse_con_lenguaje(Lenguaje::Tiny);
        assert!(parse.success, "TINY float parse: {:?}", parse.errores);
        let sem = semantic::analizar_con_ast_lenguaje(tny, parse.tree.as_ref(), Lenguaje::Tiny);
        assert!(sem.success, "TINY float sem: {:?}", sem.errores);
        let tm_tny = codegen_tm::generar_tm(tny, Lenguaje::Tiny);
        assert!(tm_tny.success && tm_tny.codigo_tm.contains("FMUL") && tm_tny.codigo_tm.contains("OUTF"));

        // Python con float(input()), / real, // entero, +=, -1.0
        let py = "x = float(input())\ny = 1 / 2\nz = 5 // 2\nmax_v = -1.0\nx += y\nprint(x)\n";
        let lex_py = lexer::analizar_con_lenguaje(py, Lenguaje::Python);
        assert!(lex_py.errores.is_empty(), "Py float lex: {:?}", lex_py.errores);
        let mut p_py = parser::Parser::new(lex_py.tokens);
        let parse_py = p_py.parse_con_lenguaje(Lenguaje::Python);
        assert!(parse_py.success, "Py float parse: {:?}", parse_py.errores);
        let sem_py = semantic::analizar_con_ast_lenguaje(py, parse_py.tree.as_ref(), Lenguaje::Python);
        assert!(sem_py.success, "Py float sem: {:?}", sem_py.errores);
        let tm_py = codegen_tm::generar_tm(py, Lenguaje::Python);
        assert!(tm_py.success && tm_py.codigo_tm.contains("INF") && tm_py.codigo_tm.contains("FDIV") && tm_py.codigo_tm.contains("OUTF"));

        // Ruby con gets.to_f, .to_f, .to_i
        let rb = "x = gets.to_f\nn = 4\nr = x + 1.0 / n.to_f\nk = r.to_i\nputs r\nputs k\n";
        let lex_rb = lexer::analizar_con_lenguaje(rb, Lenguaje::Ruby);
        assert!(lex_rb.errores.is_empty(), "Rb float lex: {:?}", lex_rb.errores);
        let mut p_rb = parser::Parser::new(lex_rb.tokens);
        let parse_rb = p_rb.parse_con_lenguaje(Lenguaje::Ruby);
        assert!(parse_rb.success, "Rb float parse: {:?}", parse_rb.errores);
        let sem_rb = semantic::analizar_con_ast_lenguaje(rb, parse_rb.tree.as_ref(), Lenguaje::Ruby);
        assert!(sem_rb.success, "Rb float sem: {:?}", sem_rb.errores);
        let tm_rb = codegen_tm::generar_tm(rb, Lenguaje::Ruby);
        assert!(tm_rb.success && tm_rb.codigo_tm.contains("INF") && tm_rb.codigo_tm.contains("ITOF") && tm_rb.codigo_tm.contains("FTOI") && tm_rb.codigo_tm.contains("OUTF"));
    }

    #[test]
    fn test_regresiones_auditoria_float_y_control() {
        // 1. Optimizer DCE no debe eliminar temporales usados con prefijo unario `-t` o `!t`
        let code_unary = r#"
        main {
            int n;
            float r;
            bool ok;
            cin >> n;
            r = -(1.0 / n);
            ok = !(r > 0.0);
            if (ok) { cout << r; }
        }
        "#;
        let inter_u = intermediate::generar_avanzado(code_unary, Lenguaje::C);
        let opt_u = optimizer::optimizar_tac(&inter_u.tac);
        assert!(opt_u.tac_optimizado.contains("int_to_float"), "DCE borró int_to_float:\n{}", opt_u.tac_optimizado);
        assert!(opt_u.tac_optimizado.contains("1.0 /"), "DCE borró 1.0 / t1:\n{}", opt_u.tac_optimizado);
        assert!(opt_u.tac_optimizado.contains("r > 0.0"), "DCE borró r > 0.0:\n{}", opt_u.tac_optimizado);

        // 2. Optimizer no debe mutar cadenas WRITE que contienen " = "
        let code_str = r#"
        main {
            int b;
            b = 99;
            cout << "a = b + c";
        }
        "#;
        let inter_s = intermediate::generar_avanzado(code_str, Lenguaje::C);
        let opt_s = optimizer::optimizar_tac(&inter_s.tac);
        assert!(opt_s.tac_optimizado.contains("WRITE \"a = b + c\""), "Optimizer alteró literal cadena:\n{}", opt_s.tac_optimizado);

        // 3. Semántico: aislamiento de ramas IF/ELSE (THEN asigna 0, ELSE divide por var)
        let code_branch = r#"
        main {
            int n;
            float r;
            cin >> n;
            if (n == 1) { n = 0; }
            else { r = 10.0 / n; }
            cout << r;
        }
        "#;
        let lex_b = lexer::analizar_con_lenguaje(code_branch, Lenguaje::C);
        let mut pb = parser::Parser::new(lex_b.tokens);
        let parse_b = pb.parse_con_lenguaje(Lenguaje::C);
        assert!(parse_b.success);
        let sem_b = semantic::analizar_con_ast_lenguaje(code_branch, parse_b.tree.as_ref(), Lenguaje::C);
        assert!(sem_b.success, "Falso positivo división/0 entre THEN y ELSE: {:?}", sem_b.errores);

        // 4. Semántico: rechazo de orden relacional sobre booleanos (`true < false`)
        let code_bool_ord = "main { bool b; b = true < false; }";
        let lex_bo = lexer::analizar_con_lenguaje(code_bool_ord, Lenguaje::C);
        let mut pbo = parser::Parser::new(lex_bo.tokens);
        let parse_bo = pbo.parse_con_lenguaje(Lenguaje::C);
        let sem_bo = semantic::analizar_con_ast_lenguaje(code_bool_ord, parse_bo.tree.as_ref(), Lenguaje::C);
        assert!(!sem_bo.success, "true < false debe generar error semántico");

        // 5. Semántico: dos bucles `for (int i = ...)` secuenciales (ámbito léxico C99)
        let code_for2 = r#"
        main {
            float s = 0.0;
            for (int i = 1; i <= 3; ++i) { s += i; }
            for (int i = 1; i <= 2; i++) { s += i; }
            cout << s;
        }
        "#;
        let lex_f2 = lexer::analizar_con_lenguaje(code_for2, Lenguaje::C);
        let mut pf2 = parser::Parser::new(lex_f2.tokens);
        let parse_f2 = pf2.parse_con_lenguaje(Lenguaje::C);
        assert!(parse_f2.success, "Parse error en for con ++i: {:?}", parse_f2.errores);
        let sem_f2 = semantic::analizar_con_ast_lenguaje(code_for2, parse_f2.tree.as_ref(), Lenguaje::C);
        assert!(sem_f2.success, "Dos for(int i=...) deben ser válidos: {:?}", sem_f2.errores);

        // 6. Switch/case/default/break en C (Ejercicio 3 Hospital)
        let code_sw = r#"
        main {
            int tipo, edad, dias;
            float costo;
            cin >> tipo >> edad >> dias;
            switch (tipo) {
                case 1: costo = dias * 25.0; break;
                case 2: costo = dias * 16.0; break;
                case 3: costo = dias * 20.0; break;
                case 4: costo = dias * 32.0; break;
                default: costo = 0.0; break;
            }
            if (edad >= 14 && edad <= 22) { costo *= 1.10; }
            cout << costo;
        }
        "#;
        let lex_sw = lexer::analizar_con_lenguaje(code_sw, Lenguaje::C);
        assert!(lex_sw.errores.is_empty());
        let mut psw = parser::Parser::new(lex_sw.tokens);
        let parse_sw = psw.parse_con_lenguaje(Lenguaje::C);
        assert!(parse_sw.success, "switch/case parse errors: {:?}", parse_sw.errores);
        let sem_sw = semantic::analizar_con_ast_lenguaje(code_sw, parse_sw.tree.as_ref(), Lenguaje::C);
        assert!(sem_sw.success, "switch/case sem errors: {:?}", sem_sw.errores);
        let tm_sw = codegen_tm::generar_tm(code_sw, Lenguaje::C);
        assert!(tm_sw.success && tm_sw.codigo_tm.contains("FMUL") && tm_sw.codigo_tm.contains("OUTF"));

        // 7. Offsets en orden de declaración (location) y preservación de `double` (8B) en mapa_memoria TM
        let code_mem = "main { int z; double m; float a; bool b; z = 1; m = 2.0; a = 3.0; b = true; }";
        let lex_m = lexer::analizar_con_lenguaje(code_mem, Lenguaje::C);
        let mut pm = parser::Parser::new(lex_m.tokens);
        let parse_m = pm.parse_con_lenguaje(Lenguaje::C);
        let sym_m = symbols::generar_con_ast_lenguaje(code_mem, parse_m.tree.as_ref(), Lenguaje::C);
        let sz_z = sym_m.simbolos.iter().find(|s| s.identificador == "z").unwrap();
        let sz_m = sym_m.simbolos.iter().find(|s| s.identificador == "m").unwrap();
        let sz_a = sym_m.simbolos.iter().find(|s| s.identificador == "a").unwrap();
        let sz_b = sym_m.simbolos.iter().find(|s| s.identificador == "b").unwrap();
        assert_eq!((sz_z.location, sz_z.offset_bytes), (Some(0), Some(0)));
        assert_eq!((sz_m.location, sz_m.tamano_bytes, sz_m.offset_bytes), (Some(1), Some(8), Some(4)));
        assert_eq!((sz_a.location, sz_a.tamano_bytes, sz_a.offset_bytes), (Some(2), Some(4), Some(12)));
        assert_eq!((sz_b.location, sz_b.tamano_bytes, sz_b.offset_bytes), (Some(3), Some(1), Some(16)));
        let tm_m = codegen_tm::generar_tm(code_mem, Lenguaje::C);
        let mem_m = tm_m.mapa_memoria.iter().find(|v| v.variable == "m").unwrap();
        assert_eq!(mem_m.tipo, "double");
        assert_eq!(mem_m.tamano_bytes, 8);

        // 8. Corto circuito real en TM para && y Backpatching con literal `true`
        let code_sc = r#"
        main {
            int n;
            cin >> n;
            if (n != 0 && 1.0 / n > 0.5 && true) { cout << "ok\n"; }
        }
        "#;
        let tm_sc = codegen_tm::generar_tm(code_sc, Lenguaje::C);
        assert!(tm_sc.codigo_tm.contains("corto circuito"), "TM debe emitir corto circuito para &&");
        assert!(tm_sc.codigo_tm.contains("* .STR 0 \"ok\\n\""), "Escape \\n mal codificado en .STR:\n{}", tm_sc.codigo_tm);
        let inter_sc = intermediate::generar_avanzado(code_sc, Lenguaje::C);
        assert!(!inter_sc.backpatching.instrucciones.iter().any(|l| l.contains("if true != 0")),
            "Backpatching no debe emitir `if true != 0`: {:?}", inter_sc.backpatching.instrucciones);
    }

    #[test]
    fn test_extension_indomito_y_archivos_grupo6() {
        assert_eq!(Lenguaje::from_extension("ejercicio1.indomito"), Lenguaje::C);
        assert_eq!(Lenguaje::from_extension("PROGRAMA.INDOMITO"), Lenguaje::C);
        assert_eq!(Lenguaje::from_extension("ejemplo.c"), Lenguaje::C);
        assert_eq!(Lenguaje::from_extension("notas.txt"), Lenguaje::C);
        assert_eq!(Lenguaje::from_extension("factorial.tny"), Lenguaje::Tiny);
        assert_eq!(Lenguaje::from_extension("promedio.py"), Lenguaje::Python);
        assert_eq!(Lenguaje::from_extension("factorial.rb"), Lenguaje::Ruby);
        assert_eq!(Lenguaje::from_extension("demo.html"), Lenguaje::Html);
        assert_eq!(Lenguaje::from_str("indomito"), Lenguaje::C);

        let programas = [
            ("ejercicio1.indomito", include_str!("../../workspace/ejercicio1.indomito")),
            ("ejercicio2.indomito", include_str!("../../workspace/ejercicio2.indomito")),
            ("ejercicio3.indomito", include_str!("../../workspace/ejercicio3.indomito")),
            ("ejercicio4.indomito", include_str!("../../workspace/ejercicio4.indomito")),
            ("ejercicio5.indomito", include_str!("../../workspace/ejercicio5.indomito")),
        ];

        for (nombre, code) in &programas {
            let lang = Lenguaje::from_extension(nombre);
            assert_eq!(lang, Lenguaje::C);
            assert!(!code.contains("cin"), "{} no debe usar cin", nombre);
            assert!(!code.contains("cout"), "{} no debe usar cout", nombre);

            let lex = lexer::analizar_con_lenguaje(code, lang);
            assert!(lex.errores.is_empty(), "{} lex errors: {:?}", nombre, lex.errores);

            let mut p = parser::Parser::new(lex.tokens);
            let parse = p.parse_con_lenguaje(lang);
            assert!(parse.success, "{} parse errors: {:?}", nombre, parse.errores);

            let sem = semantic::analizar_con_ast_lenguaje(code, parse.tree.as_ref(), lang);
            assert!(sem.success, "{} semantic errors: {:?}", nombre, sem.errores);

            let sym = symbols::generar_con_ast_lenguaje(code, parse.tree.as_ref(), lang);
            assert!(sym.success && !sym.simbolos.is_empty(), "{} symbols vacíos", nombre);

            let inter = intermediate::generar_avanzado(code, lang);
            assert!(inter.success, "{} intermediate falló", nombre);
            assert!(!inter.tac.is_empty(), "{} TAC vacío", nombre);
            assert!(!inter.cuadruplos.is_empty(), "{} cuádruplos vacíos", nombre);
            assert!(!inter.triplos.is_empty(), "{} tríplos vacíos", nombre);
            assert!(!inter.codigo_p.is_empty(), "{} P-code vacío", nombre);

            let opt = optimizer::optimizar_tac(&inter.tac);
            assert!(opt.success && !opt.bloques_basicos.is_empty(), "{} opt falló", nombre);

            let tm = codegen_tm::generar_tm(code, lang);
            assert!(tm.success && tm.codigo_tm.contains("HALT"), "{} TM falló", nombre);
        }

        // Ejercicio 1 es estrictamente secuencial: 1 bloque básico, sin saltos ni ciclos
        let inter1 = intermediate::generar_avanzado(programas[0].1, Lenguaje::C);
        let opt1 = optimizer::optimizar_tac(&inter1.tac);
        assert_eq!(opt1.bloques_basicos.len(), 1, "Ej1 debe ser estrictamente secuencial");
        assert!(opt1.ciclos.is_empty(), "Ej1 no debe tener ciclos");

        // Ejercicio 2 y 3 son selectivos: sin ciclos, con ramas if/switch
        let inter2 = intermediate::generar_avanzado(programas[1].1, Lenguaje::C);
        let opt2 = optimizer::optimizar_tac(&inter2.tac);
        assert!(opt2.bloques_basicos.len() >= 3, "Ej2 debe tener ramas selectivas");
        assert!(opt2.ciclos.is_empty(), "Ej2 no debe tener ciclos");
        let tm2 = codegen_tm::generar_tm(programas[1].1, Lenguaje::C);
        assert!(tm2.codigo_tm.contains(".STR 0 \"aprobado=1\""));
        assert!(tm2.codigo_tm.contains(".STR 1 \"reprobado=0\""));

        let inter3 = intermediate::generar_avanzado(programas[2].1, Lenguaje::C);
        let opt3 = optimizer::optimizar_tac(&inter3.tac);
        assert!(opt3.bloques_basicos.len() >= 5, "Ej3 debe tener selectiva múltiple + if");
        assert!(opt3.ciclos.is_empty(), "Ej3 no debe tener ciclos");

        // Ejercicio 4 y 5 son repetitivos: deben tener al menos 1 y 2 ciclos respectivamente
        let inter4 = intermediate::generar_avanzado(programas[3].1, Lenguaje::C);
        let opt4 = optimizer::optimizar_tac(&inter4.tac);
        assert!(!opt4.ciclos.is_empty(), "Ej4 debe detectar ciclo en CFG");

        let inter5 = intermediate::generar_avanzado(programas[4].1, Lenguaje::C);
        let opt5 = optimizer::optimizar_tac(&inter5.tac);
        assert!(opt5.ciclos.len() >= 2, "Ej5 debe detectar ciclos anidados en CFG: {:?}", opt5.ciclos);
    }
}
