/**
 * IDE Indómito - Generación de Código Intermedio de 3 Direcciones (3AC) (Client-side / WebAssembly Ready)
 * Fase 3: Recorrido del AST, función newtemp(), instrucciones x = y op z, copias y saltos condicionales
 */
const IntermediateCodeGenerator = {
    generar(codigo, astResult) {
        if (typeof codigo !== 'string') codigo = '';

        let ast = null;
        if (astResult && astResult.tree) {
            ast = astResult.tree;
        } else if (typeof Lexer !== 'undefined' && typeof Parser !== 'undefined') {
            const lex = Lexer.analizar(codigo);
            const parser = new Parser(lex.tokens);
            const res = parser.parse();
            ast = res.tree;
        }

        if (!ast) {
            return "--- GENERACIÓN DE CÓDIGO INTERMEDIO (3 Direcciones) ---\n\nError: No se pudo generar el AST para el código.\n";
        }

        let output = "--- GENERACIÓN DE CÓDIGO INTERMEDIO (3 Direcciones - Basado en AST) ---\n\n";
        let tempCounter = 1;
        let labelCounter = 1;

        const tiposVars = {};
        const recolectarTipos = (n) => {
            if (!n) return;
            if ((n.name || '').startsWith('Declaración Variable') && n.children) {
                let tp = 'int';
                for (const c of n.children) {
                    if (c.name && c.name.startsWith('Tipo:')) {
                        const raw = c.name.replace('Tipo:', '').trim().toLowerCase();
                        tp = (raw === 'float' || raw === 'double' || raw === 'real') ? 'float'
                            : (raw === 'bool') ? 'bool' : 'int';
                        break;
                    }
                }
                for (const c of n.children) {
                    if (c.name && c.name.startsWith('ID:')) {
                        const id = c.name.replace('ID:', '').trim();
                        if (id && !tiposVars[id]) tiposVars[id] = tp;
                    }
                }
            }
            if (n.children && Array.isArray(n.children)) n.children.forEach(recolectarTipos);
        };
        recolectarTipos(ast);

        const newtemp = () => `t${tempCounter++}`;
        const newlabel = () => `L${labelCounter++}`;
        const emit = (line) => { output += line + '\n'; };

        // Evaluación de Expresiones en Postorden (x = y op z) con coerción implícita int -> float
        const generarExpresionConTipo = (nodo) => {
            if (!nodo) return { val: '', tipo: 'int' };

            const name = nodo.name || '';

            // Hojas
            if (name.startsWith('Número: ')) {
                const v = name.replace('Número: ', '').trim();
                return { val: v, tipo: v.includes('.') ? 'float' : 'int' };
            }
            if (name.startsWith('Booleano: ')) {
                return { val: name.replace('Booleano: ', '').trim(), tipo: 'bool' };
            }
            if (name.startsWith('Identificador: ')) {
                const id = name.replace('Identificador: ', '').trim();
                return { val: id, tipo: tiposVars[id] || 'int' };
            }

            // Conversión explícita
            if (name.startsWith('Conversión (') && nodo.children && nodo.children[0]) {
                const target = name.includes('int') ? 'int' : 'float';
                const inner = generarExpresionConTipo(nodo.children[0]);
                if (target === 'float' && inner.tipo !== 'float') {
                    const temp = newtemp();
                    emit(`${temp} = int_to_float ${inner.val}`);
                    return { val: temp, tipo: 'float' };
                }
                if (target === 'int' && inner.tipo === 'float') {
                    const temp = newtemp();
                    emit(`${temp} = float_to_int ${inner.val}`);
                    return { val: temp, tipo: 'int' };
                }
                return { val: inner.val, tipo: target };
            }

            // Agrupación
            if (name.startsWith('Agrupación') && nodo.children && nodo.children[0]) {
                return generarExpresionConTipo(nodo.children[0]);
            }

            // Unaria
            if (name.startsWith('Op Unaria') && nodo.children && nodo.children[0]) {
                const inner = generarExpresionConTipo(nodo.children[0]);
                if (name.includes('+') && !name.includes('++')) return inner;
                const temp = newtemp();
                const uno = inner.tipo === 'float' ? '1.0' : '1';
                if (name.includes('!')) {
                    emit(`${temp} = !${inner.val}`);
                    return { val: temp, tipo: 'bool' };
                } else if (name.includes('++')) {
                    emit(`${temp} = ${inner.val} + ${uno}`);
                    return { val: temp, tipo: inner.tipo };
                } else if (name.includes('--')) {
                    emit(`${temp} = ${inner.val} - ${uno}`);
                    return { val: temp, tipo: inner.tipo };
                } else if (name.includes('-')) {
                    emit(`${temp} = -${inner.val}`);
                    return { val: temp, tipo: inner.tipo };
                }
                return { val: temp, tipo: inner.tipo };
            }

            // Binarias
            let op = '';
            if (name.startsWith('Operación Aditiva')) {
                op = name.includes('+') ? '+' : '-';
            } else if (name.startsWith('Operación Multiplicativa')) {
                if (name.includes('*')) op = '*';
                else if (name.includes('/')) op = '/';
                else if (name.includes('%')) op = '%';
            } else if (name.startsWith('Potencia')) {
                op = '^';
            } else if (name.startsWith('Operación Relacional')) {
                if (name.includes('<=')) op = '<=';
                else if (name.includes('>=')) op = '>=';
                else if (name.includes('==')) op = '==';
                else if (name.includes('!=')) op = '!=';
                else if (name.includes('<')) op = '<';
                else if (name.includes('>')) op = '>';
            } else if (name.startsWith('Op Lógico')) {
                if (name.includes('&&')) op = '&&';
                else if (name.includes('||')) op = '||';
            }

            if (op && nodo.children) {
                let left = { val: '', tipo: 'int' };
                let right = { val: '', tipo: 'int' };
                nodo.children.forEach(c => {
                    if (c.name === 'Izq' || c.name === 'Base') {
                        if (c.children && c.children[0]) left = generarExpresionConTipo(c.children[0]);
                    } else if (c.name === 'Der' || c.name === 'Exponente') {
                        if (c.children && c.children[0]) right = generarExpresionConTipo(c.children[0]);
                    }
                });

                const esRel = ['<', '>', '<=', '>=', '==', '!='].includes(op);
                const esLog = ['&&', '||'].includes(op);
                const esFloat = !esLog && op !== '%' && (left.tipo === 'float' || right.tipo === 'float');
                let arg1 = left.val;
                let arg2 = right.val;
                if (esFloat) {
                    if (left.tipo !== 'float') {
                        const c1 = newtemp();
                        emit(`${c1} = int_to_float ${arg1}`);
                        arg1 = c1;
                    }
                    if (right.tipo !== 'float') {
                        const c2 = newtemp();
                        emit(`${c2} = int_to_float ${arg2}`);
                        arg2 = c2;
                    }
                }

                const temp = newtemp();
                emit(`${temp} = ${arg1} ${op} ${arg2}`);
                const resTipo = (esRel || esLog) ? 'bool' : (esFloat ? 'float' : 'int');
                return { val: temp, tipo: resTipo };
            }

            return { val: '', tipo: 'int' };
        };

        const generarExpresion = (nodo) => generarExpresionConTipo(nodo).val;

        // Generación de Sentencias y Saltos Condicionales
        const generarSentencias = (nodo) => {
            if (!nodo) return;

            const name = nodo.name || '';
            const linea = nodo.linea || 1;

            if (name.startsWith('Asignación') && nodo.children) {
                let destino = '';
                const varHijo = nodo.children.find(c => c.name && c.name.startsWith('Variable: '));
                if (varHijo) destino = varHijo.name.replace('Variable: ', '').trim();

                const valHijo = nodo.children.find(c => c.name === 'Valor');
                if (valHijo && valHijo.children && valHijo.children[0]) {
                    emit(`; Línea ${linea}`);
                    const res = generarExpresionConTipo(valHijo.children[0]);
                    let valor = res.val;
                    if (tiposVars[destino] === 'float' && res.tipo !== 'float') {
                        const conv = newtemp();
                        emit(`${conv} = int_to_float ${valor}`);
                        valor = conv;
                    }
                    emit(`${destino} = ${valor}\n`);
                }
                return;
            }

            if ((name.startsWith('Incremento') || name.startsWith('Decremento')) && nodo.children) {
                const op = name.includes('++') ? '+' : '-';
                const varHijo = nodo.children.find(c => c.name && c.name.startsWith('Variable: '));
                if (varHijo) {
                    const id = varHijo.name.replace('Variable: ', '').trim();
                    const temp = newtemp();
                    const uno = tiposVars[id] === 'float' ? '1.0' : '1';
                    emit(`; Línea ${linea}`);
                    emit(`${temp} = ${id} ${op} ${uno}`);
                    emit(`${id} = ${temp}\n`);
                }
                return;
            }

            if ((name.startsWith('Sentencia IN') || name === 'Entrada (cin)') && nodo.children) {
                nodo.children.forEach(c => {
                    if (c.name && (c.name.startsWith('ID: ') || c.name.startsWith('Destino:') || c.name.startsWith('Destino (float):'))) {
                        const id = c.name.split(':')[1].trim();
                        emit(`; Línea ${linea}`);
                        emit(`READ ${id}\n`);
                    }
                });
                return;
            }

            if (name.startsWith('Salida (cout)') && nodo.children) {
                emit(`; Línea ${linea}`);
                nodo.children.forEach(c => {
                    if (c.name && c.name.startsWith('Cadena: ')) {
                        emit(`WRITE ${c.name.replace('Cadena: ', '')}`);
                    } else {
                        const val = generarExpresion(c);
                        emit(`WRITE ${val}`);
                    }
                });
                emit('');
                return;
            }

            if (name.startsWith('Sentencia IF') && nodo.children) {
                const lElse = newlabel();
                const lEnd = newlabel();
                let tieneElse = false;

                emit(`; Estructura IF (Línea ${linea})`);

                const condHijo = nodo.children.find(c => c.name === 'Condición');
                if (condHijo && condHijo.children && condHijo.children[0]) {
                    const condVal = generarExpresion(condHijo.children[0]);
                    emit(`if_false ${condVal} goto ${lElse}`);
                }

                const thenHijo = nodo.children.find(c => c.name === 'Bloque THEN');
                if (thenHijo && thenHijo.children) {
                    thenHijo.children.forEach(generarSentencias);
                }

                const elseHijo = nodo.children.find(c => c.name === 'Bloque ELSE');
                if (elseHijo && elseHijo.children && elseHijo.children.length > 0) {
                    tieneElse = true;
                }

                if (tieneElse) {
                    emit(`goto ${lEnd}`);
                    emit(`${lElse}:`);
                    elseHijo.children.forEach(generarSentencias);
                    emit(`${lEnd}:\n`);
                } else {
                    emit(`${lElse}:\n`);
                }
                return;
            }

            if (name.startsWith('Bucle WHILE') && nodo.children) {
                const lStart = newlabel();
                const lEnd = newlabel();

                emit(`; Bucle WHILE (Línea ${linea})`);
                emit(`${lStart}:`);

                const condHijo = nodo.children.find(c => c.name === 'Condición');
                if (condHijo && condHijo.children && condHijo.children[0]) {
                    const condVal = generarExpresion(condHijo.children[0]);
                    emit(`if_false ${condVal} goto ${lEnd}`);
                }

                const cuerpoHijo = nodo.children.find(c => c.name === 'Cuerpo');
                if (cuerpoHijo && cuerpoHijo.children) {
                    cuerpoHijo.children.forEach(generarSentencias);
                }

                emit(`goto ${lStart}`);
                emit(`${lEnd}:\n`);
                return;
            }

            if (name.startsWith('Bucle DO-') && nodo.children) {
                const lStart = newlabel();
                const esUntil = name.includes('UNTIL');

                emit(`; ${name} (Línea ${linea})`);
                emit(`${lStart}:`);

                const cuerpoHijo = nodo.children.find(c => c.name === 'Cuerpo');
                if (cuerpoHijo && cuerpoHijo.children) {
                    cuerpoHijo.children.forEach(generarSentencias);
                }

                const condHijo = nodo.children.find(c => c.name === 'Condición');
                if (condHijo && condHijo.children && condHijo.children[0]) {
                    const condVal = generarExpresion(condHijo.children[0]);
                    if (esUntil) {
                        emit(`if_false ${condVal} goto ${lStart}\n`);
                    } else {
                        emit(`if ${condVal} goto ${lStart}\n`);
                    }
                }
                return;
            }

            if (nodo.children && Array.isArray(nodo.children)) {
                nodo.children.forEach(generarSentencias);
            }
        };

        generarSentencias(ast);
        emit('; Generación finalizada exitosamente.');
        return output;
    }
};

if (typeof window !== 'undefined') {
    window.IntermediateCodeGenerator = IntermediateCodeGenerator;
}
