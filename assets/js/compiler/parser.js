/**
 * IDE Indómito - Analizador Sintáctico y Constructor AST (Client-side / WebAssembly Ready)
 * Modulo Sintactico AST Client-side
 */
class Parser {
    constructor(tokens) {
        this.tokens = (tokens || []).filter(t => t.tipo !== 'COM_MULTI' && t.tipo !== 'COM_SIMPLE');
        this.pos = 0;
        this.total = this.tokens.length;
        this.errores = [];
        this.panicMode = false;
    }

    current() {
        return this.pos < this.total ? this.tokens[this.pos] : (this.tokens[this.total - 1] || { tipo: 'EOF', lexema: 'EOF', linea: 1, col: 1 });
    }

    advance() {
        if (this.pos < this.total - 1) {
            this.pos++;
        }
    }

    matchLexema(esperado) {
        const t = this.current();
        if (t.lexema === esperado) {
            this.advance();
            return true;
        }
        this.error(`Se esperaba '${esperado}' pero se encontró '${t.lexema}'`);
        return false;
    }

    error(msg) {
        if (this.panicMode) return;
        this.panicMode = true;
        const t = this.current();
        this.errores.push({
            linea: t.linea || 1,
            col: t.col || 1,
            len: (t.lexema || '').length,
            msg: msg
        });
    }

    synchronize() {
        this.panicMode = false;
        while (this.current().tipo !== 'EOF') {
            if (this.current().lexema === ';') {
                this.advance();
                return;
            }
            switch (this.current().lexema) {
                case 'int': case 'float': case 'double': case 'bool': case 'real':
                case 'if': case 'while': case 'do': case 'for': case 'switch':
                case 'case': case 'default': case 'cin': case 'cout':
                case 'printf': case 'scanf': case 'return':
                case '}': case 'end': case 'else': case 'then':
                    return;
            }
            this.advance();
        }
    }

    parse() {
        if (this.total === 0) {
            return {
                success: true,
                tree: null,
                errores: []
            };
        }
        const ast = this.programa();
        if (this.current().tipo !== 'EOF') {
            this.error("Código inesperado al final del archivo.");
        }
        return {
            success: this.errores.length === 0,
            tree: ast,
            errores: this.errores
        };
    }

    programa() {
        const tMain = this.current();

        // Soportar tanto `main {` (Indómito) como `int main() {` / `void main() {` (C estándar)
        if ((tMain.lexema === 'int' || tMain.lexema === 'void')
            && this.pos + 1 < this.total
            && this.tokens[this.pos + 1].lexema === 'main') {
            this.advance(); // int/void
            this.advance(); // main
            if (this.current().lexema === '(') {
                this.advance();
                while (this.current().tipo !== 'EOF' && this.current().lexema !== ')') {
                    this.advance();
                }
                if (this.current().lexema === ')') this.advance();
            }
        } else if (!this.matchLexema('main')) {
            this.error("El programa debe iniciar con 'main'");
            this.synchronize();
        }

        if (!this.matchLexema('{')) {
            while (this.current().tipo !== 'EOF') {
                if (this.current().lexema === '{' && (this.current().col || 1) === 1) {
                    break;
                }
                this.advance();
            }
            if (this.current().lexema === '{') {
                this.advance();
            } else {
                this.error("Se esperaba '{' después de main");
            }
        }

        const nodos = this.lista_declaracion();

        if (this.current().lexema === '}') {
            this.advance();
        } else {
            this.error("Se esperaba '}' al final del programa");
        }

        return {
            name: 'Programa Principal',
            linea: tMain.linea || 1,
            children: nodos
        };
    }

    lista_declaracion() {
        let nodos = [];
        while (this.current().tipo !== 'EOF' && this.current().lexema !== '}') {
            const nodo = this.declaracion();
            if (nodo) {
                if (Array.isArray(nodo)) {
                    nodos = nodos.concat(nodo);
                } else {
                    nodos.push(nodo);
                }
            }
            if (this.panicMode) {
                this.synchronize();
            }
        }
        return nodos;
    }

    declaracion() {
        const t = this.current();
        if (['int', 'float', 'double', 'bool', 'real'].includes(t.lexema)) {
            return this.declaracion_variable();
        } else {
            return this.sentencia();
        }
    }

    declaracion_variable() {
        const t = this.current();
        const tipo = this.tipo();
        const ids = [];
        const inits = [];

        const first = this.current();
        if (first.tipo === 'ID') {
            ids.push({ valor: first.lexema, linea: first.linea });
            this.advance();
            if (this.current().lexema === '=') {
                this.advance();
                const expr = this.expresion();
                if (expr) inits.push({ id: first, expr });
            }
            while (this.current().lexema === ',') {
                this.advance();
                const t2 = this.current();
                if (t2.tipo === 'ID') {
                    ids.push({ valor: t2.lexema, linea: t2.linea });
                    this.advance();
                    if (this.current().lexema === '=') {
                        this.advance();
                        const expr = this.expresion();
                        if (expr) inits.push({ id: t2, expr });
                    }
                } else {
                    this.error("Se esperaba un identificador después de ','");
                    break;
                }
            }
        } else {
            this.error("Se esperaba un identificador");
        }

        if (tipo && ids.length > 0) {
            const nodos = [{ name: 'Tipo: ' + tipo.valor, linea: tipo.linea }];
            for (const id of ids) {
                nodos.push({ name: 'ID: ' + id.valor, linea: id.linea });
            }
            if (!this.matchLexema(';')) this.synchronize();
            const declNode = {
                name: 'Declaración Variable',
                linea: t.linea,
                children: nodos
            };
            if (inits.length === 0) return declNode;
            const out = [declNode];
            for (const item of inits) {
                out.push({
                    name: 'Asignación (=)',
                    linea: item.id.linea,
                    children: [
                        { name: 'Variable: ' + item.id.lexema, linea: item.id.linea },
                        { name: 'Valor', linea: item.id.linea, children: [item.expr] }
                    ]
                });
            }
            return out;
        }
        return null;
    }

    tipo() {
        const t = this.current();
        if (['int', 'float', 'double', 'bool', 'real'].includes(t.lexema)) {
            this.advance();
            return { valor: t.lexema, linea: t.linea };
        }
        this.error("Se esperaba un tipo de dato");
        return null;
    }

    isDoWhileTerminator() {
        if (this.current().lexema === 'until') return true;
        if (this.current().lexema !== 'while') return false;
        // Si hay un 'until' pendiente para este do, entonces 'while' es un bucle anidado, no el terminador
        let posAux = this.pos;
        let foundUntil = false;
        let braceDepth = 0;
        while (posAux < this.total) {
            const tok = this.tokens[posAux];
            if (tok.lexema === '{') braceDepth++;
            else if (tok.lexema === '}') braceDepth--;
            if (braceDepth <= 0 && tok.lexema === 'until') {
                foundUntil = true;
                break;
            }
            if (tok.lexema === 'main' || tok.tipo === 'EOF') break;
            posAux++;
        }
        if (foundUntil) return false;

        const saved = this.pos;
        this.advance();
        this.expresion();
        const next = this.current().lexema;
        this.pos = saved;
        return next !== '{';
    }

    lista_sentencias_do_cuerpo() {
        let nodos = [];
        while (this.current().tipo !== 'EOF' && this.current().lexema !== '}' && this.current().lexema !== 'until') {
            if (this.isDoWhileTerminator()) break;
            const nodo = this.sentencia();
            if (nodo) {
                if (Array.isArray(nodo)) {
                    nodos = nodos.concat(nodo);
                } else {
                    nodos.push(nodo);
                }
            }
            if (this.panicMode) {
                this.synchronize();
            }
        }
        return nodos;
    }

    lista_sentencias(extra_stops = []) {
        let nodos = [];
        const stops = ['end', 'else', '}', ...extra_stops];
        while (this.current().tipo !== 'EOF' && !stops.includes(this.current().lexema)) {
            const nodo = this.sentencia();
            if (nodo) {
                if (Array.isArray(nodo)) {
                    nodos = nodos.concat(nodo);
                } else {
                    nodos.push(nodo);
                }
            }
            if (this.panicMode) {
                this.synchronize();
            }
        }
        return nodos;
    }

    sentencia() {
        const t = this.current();
        if (t.lexema === ';') {
            this.advance();
            return null;
        }

        if (t.lexema === '{') {
            this.advance();
            const nodos = this.lista_sentencias();
            if (!this.matchLexema('}')) this.synchronize();
            return { name: 'Llaves', linea: t.linea, children: nodos };
        }

        switch (t.lexema) {
            case 'if': return this.seleccion();
            case 'while': return this.iteracion();
            case 'do': return this.repeticion();
            case 'for': return this.sent_for_c();
            case 'switch': return this.sent_switch_c();
            case 'cin': return this.sent_in();
            case 'cout': return this.sent_in_out('cout');
            case 'printf': return this.sent_printf();
            case 'scanf': return this.sent_scanf();
            case 'return': return this.sent_return();
            case 'int': case 'float': case 'double': case 'bool': case 'real': case 'char':
                this.error("Declaración de variable no permitida en este ámbito");
                this.panicMode = false;
                this.declaracion_variable();
                return null;
            default:
                if (t.tipo === 'ID') {
                    return this.asignacion();
                } else if (['+', '-', '*', '/'].includes(t.lexema)) {
                    this.error(`Expresión incompleta. Se encontró '${t.lexema}'`);
                    this.panicMode = false;
                    this.advance();
                    if (this.current().lexema === ';') this.advance();
                    return { name: 'Expresión incompleta: ' + t.lexema, linea: t.linea };
                } else {
                    this.error(`Sentencia inválida. Se encontró '${t.lexema}'`);
                    this.advance();
                    return { name: 'Sentencia inválida: ' + t.lexema, linea: t.linea };
                }
        }
    }

    asignacion() {
        const t = this.current();
        this.advance(); // Consume ID

        if (this.current().lexema === '++' || this.current().lexema === '--') {
            const op = this.current().lexema;
            this.advance();
            if (!this.matchLexema(';')) this.synchronize();
            return {
                name: (op === '++') ? 'Incremento (++)' : 'Decremento (--)',
                linea: t.linea,
                children: [
                    { name: 'Variable: ' + t.lexema, linea: t.linea }
                ]
            };
        }

        if (['+=', '-=', '*=', '/='].includes(this.current().lexema)) {
            const opChar = this.current().lexema[0];
            this.advance();
            const exp = this.sent_expresion();
            const opName = (opChar === '+' || opChar === '-')
                ? `Operación Aditiva (${opChar})`
                : `Operación Multiplicativa (${opChar})`;
            return {
                name: 'Asignación (=)',
                linea: t.linea,
                children: [
                    { name: 'Variable: ' + t.lexema, linea: t.linea },
                    {
                        name: 'Valor',
                        linea: t.linea,
                        children: [{
                            name: opName,
                            linea: t.linea,
                            children: [
                                { name: 'Izq', children: [{ name: 'Identificador: ' + t.lexema, linea: t.linea }] },
                                { name: 'Der', children: exp ? [exp] : [] }
                            ]
                        }]
                    }
                ]
            };
        }

        if (this.matchLexema('=')) {
            const exp = this.sent_expresion();
            return {
                name: 'Asignación (=)',
                linea: t.linea,
                children: [
                    { name: 'Variable: ' + t.lexema, linea: t.linea },
                    { name: 'Valor', linea: t.linea, children: exp ? [exp] : [] }
                ]
            };
        }

        if (['+', '-', '*', '/'].includes(this.current().lexema)) {
            const op = this.current().lexema;
            this.advance();
            this.error(`Expresión incompleta tras '${t.lexema}${op}'`);
            this.panicMode = false;
            if (this.current().lexema === ';') this.advance();
            return {
                name: 'Expresión incompleta: ' + t.lexema + op,
                linea: t.linea,
                children: [{ name: 'Variable: ' + t.lexema, linea: t.linea }]
            };
        }

        this.error(`Se esperaba '=' o '++' o '--' pero se encontró '${this.current().lexema}'`);
        this.panicMode = false;
        this.synchronize();
        return { name: 'Asignación inválida: ' + t.lexema, linea: t.linea };
    }

    sent_expresion() {
        if (this.current().lexema === ';') {
            this.advance();
            return null;
        }
        const exp = this.expresion();
        if (!this.matchLexema(';')) this.synchronize();
        return exp;
    }

    seleccion() {
        const t = this.current();
        this.advance(); // Consume if
        const exp = this.expresion();
        let cuerpoThen = [];
        let cuerpoElse = [];

        if (this.current().lexema === '{') {
            this.advance();
            cuerpoThen = this.lista_sentencias();
            if (!this.matchLexema('}')) this.synchronize();
            if (this.current().lexema === 'else') {
                this.advance();
                if (this.current().lexema === '{') {
                    this.advance();
                    cuerpoElse = this.lista_sentencias();
                    if (!this.matchLexema('}')) this.synchronize();
                } else if (this.current().lexema === 'if') {
                    cuerpoElse = [this.seleccion()];
                } else {
                    cuerpoElse = this.lista_sentencias(['end']);
                    if (this.current().lexema === 'end') this.advance();
                }
            }
        } else {
            if (!this.matchLexema('then')) {
                this.panicMode = false; // Recuperación inteligente
            }

            cuerpoThen = this.lista_sentencias(['else', 'end']);

            if (this.current().lexema === 'else') {
                this.advance();
                if (this.current().lexema === '{') {
                    this.advance();
                    cuerpoElse = this.lista_sentencias();
                    if (!this.matchLexema('}')) this.synchronize();
                } else {
                    cuerpoElse = this.lista_sentencias(['end']);
                    if (!this.matchLexema('end')) this.synchronize();
                }
            } else if (!this.matchLexema('end')) {
                this.synchronize();
            }
        }

        const children = [
            { name: 'Condición', linea: t.linea, children: exp ? [exp] : [] },
            { name: 'Bloque THEN', linea: t.linea, children: cuerpoThen }
        ];
        if (cuerpoElse.length > 0) {
            children.push({ name: 'Bloque ELSE', linea: t.linea, children: cuerpoElse });
        }

        return {
            name: 'Sentencia IF',
            linea: t.linea,
            children: children
        };
    }

    sent_for_c() {
        const t = this.current();
        this.advance(); // for
        this.matchLexema('(');
        let initNodes = [];
        if (this.current().lexema !== ';') {
            if (['int', 'float', 'double', 'real'].includes(this.current().lexema)) {
                const decl = this.declaracion_variable();
                initNodes = Array.isArray(decl) ? decl : (decl ? [decl] : []);
            } else if (this.current().tipo === 'ID') {
                initNodes.push(this.asignacion());
            } else {
                while (this.current().tipo !== 'EOF' && this.current().lexema !== ';') this.advance();
                this.matchLexema(';');
            }
        } else {
            this.advance();
        }
        const cond = (this.current().lexema !== ';') ? this.expresion() : null;
        this.matchLexema(';');
        let step = null;
        if (this.current().lexema !== ')') {
            const cur = this.current();
            if (cur.lexema === '++' || cur.lexema === '--') {
                const op = cur.lexema;
                this.advance();
                const idT = this.current();
                if (idT.tipo === 'ID') {
                    this.advance();
                    step = {
                        name: 'Asignación (=)', linea: idT.linea,
                        children: [
                            { name: 'Variable: ' + idT.lexema, linea: idT.linea },
                            {
                                name: 'Valor', linea: idT.linea,
                                children: [{
                                    name: `Operación Aditiva (${op === '++' ? '+' : '-'})`, linea: idT.linea,
                                    children: [
                                        { name: 'Izq', children: [{ name: 'Identificador: ' + idT.lexema, linea: idT.linea }] },
                                        { name: 'Der', children: [{ name: 'Número: 1', linea: idT.linea }] }
                                    ]
                                }]
                            }
                        ]
                    };
                }
            } else if (cur.tipo === 'ID') {
                const idT = cur;
                this.advance();
                if (this.current().lexema === '++' || this.current().lexema === '--') {
                    const op = this.current().lexema;
                    this.advance();
                    step = {
                        name: 'Asignación (=)', linea: idT.linea,
                        children: [
                            { name: 'Variable: ' + idT.lexema, linea: idT.linea },
                            {
                                name: 'Valor', linea: idT.linea,
                                children: [{
                                    name: `Operación Aditiva (${op === '++' ? '+' : '-'})`, linea: idT.linea,
                                    children: [
                                        { name: 'Izq', children: [{ name: 'Identificador: ' + idT.lexema, linea: idT.linea }] },
                                        { name: 'Der', children: [{ name: 'Número: 1', linea: idT.linea }] }
                                    ]
                                }]
                            }
                        ]
                    };
                } else if (['+=', '-=', '*=', '/='].includes(this.current().lexema)) {
                    const opChar = this.current().lexema[0];
                    this.advance();
                    const val = this.expresion();
                    const opName = (opChar === '+' || opChar === '-') ? `Operación Aditiva (${opChar})` : `Operación Multiplicativa (${opChar})`;
                    step = {
                        name: 'Asignación (=)', linea: idT.linea,
                        children: [
                            { name: 'Variable: ' + idT.lexema, linea: idT.linea },
                            {
                                name: 'Valor', linea: idT.linea,
                                children: [{
                                    name: opName, linea: idT.linea,
                                    children: [
                                        { name: 'Izq', children: [{ name: 'Identificador: ' + idT.lexema, linea: idT.linea }] },
                                        { name: 'Der', children: val ? [val] : [] }
                                    ]
                                }]
                            }
                        ]
                    };
                } else if (this.current().lexema === '=') {
                    this.advance();
                    const val = this.expresion();
                    step = {
                        name: 'Asignación (=)', linea: idT.linea,
                        children: [
                            { name: 'Variable: ' + idT.lexema, linea: idT.linea },
                            { name: 'Valor', linea: idT.linea, children: val ? [val] : [] }
                        ]
                    };
                }
            }
        }
        while (this.current().tipo !== 'EOF' && this.current().lexema !== ')') this.advance();
        this.matchLexema(')');
        let cuerpo = [];
        if (this.current().lexema === '{') {
            this.advance();
            cuerpo = this.lista_sentencias();
            this.matchLexema('}');
        } else {
            const s = this.sentencia();
            if (s) cuerpo = Array.isArray(s) ? s : [s];
        }
        if (step) cuerpo.push(step);
        const whileNode = {
            name: 'Bucle WHILE', linea: t.linea,
            children: [
                { name: 'Condición', linea: t.linea, children: cond ? [cond] : [] },
                { name: 'Cuerpo', linea: t.linea, children: cuerpo }
            ]
        };
        return { name: 'Bucle FOR', linea: t.linea, children: [...initNodes, whileNode] };
    }

    sent_switch_c() {
        const t = this.current();
        this.advance(); // switch
        this.matchLexema('(');
        const swExpr = this.expresion();
        this.matchLexema(')');
        if (!this.matchLexema('{')) {
            this.synchronize();
            return { name: 'Sentencia SWITCH', linea: t.linea, children: [] };
        }
        const cases = [];
        let defaultBody = [];
        while (this.current().tipo !== 'EOF' && this.current().lexema !== '}') {
            if (this.current().lexema === 'case') {
                const cLinea = this.current().linea;
                const vals = [];
                while (this.current().lexema === 'case') {
                    this.advance();
                    const v = this.expresion();
                    if (v) vals.push(v);
                    if (!this.matchLexema(':')) this.panicMode = false;
                }
                const body = [];
                while (this.current().tipo !== 'EOF' && !['case', 'default', '}'].includes(this.current().lexema)) {
                    if (this.current().lexema === 'break') {
                        this.advance();
                        if (this.current().lexema === ';') this.advance();
                        break;
                    }
                    const s = this.sentencia();
                    if (s) body.push(...(Array.isArray(s) ? s : [s]));
                    if (this.panicMode) this.synchronize();
                }
                cases.push({ vals, body, cLinea });
            } else if (this.current().lexema === 'default') {
                this.advance();
                if (!this.matchLexema(':')) this.panicMode = false;
                while (this.current().tipo !== 'EOF' && !['case', 'default', '}'].includes(this.current().lexema)) {
                    if (this.current().lexema === 'break') {
                        this.advance();
                        if (this.current().lexema === ';') this.advance();
                        break;
                    }
                    const s = this.sentencia();
                    if (s) defaultBody.push(...(Array.isArray(s) ? s : [s]));
                    if (this.panicMode) this.synchronize();
                }
            } else {
                this.error(`Se esperaba 'case', 'default' o '}' dentro de switch`);
                this.advance();
                this.panicMode = false;
            }
        }
        this.matchLexema('}');
        let elseNodes = defaultBody;
        if (swExpr) {
            for (let i = cases.length - 1; i >= 0; i--) {
                const { vals, body, cLinea } = cases[i];
                if (!vals.length) continue;
                let cond = null;
                for (const v of vals) {
                    const eq = {
                        name: 'Operación Relacional (==)', linea: cLinea,
                        children: [
                            { name: 'Izq', linea: cLinea, children: [JSON.parse(JSON.stringify(swExpr))] },
                            { name: 'Der', linea: cLinea, children: [v] }
                        ]
                    };
                    cond = cond ? {
                        name: 'Op Lógico (||)', linea: cLinea,
                        children: [
                            { name: 'Izq', linea: cLinea, children: [cond] },
                            { name: 'Der', linea: cLinea, children: [eq] }
                        ]
                    } : eq;
                }
                const ch = [
                    { name: 'Condición', linea: cLinea, children: cond ? [cond] : [] },
                    { name: 'Bloque THEN', linea: cLinea, children: body }
                ];
                if (elseNodes.length) ch.push({ name: 'Bloque ELSE', linea: cLinea, children: elseNodes });
                elseNodes = [{ name: 'Sentencia IF', linea: cLinea, children: ch }];
            }
        }
        return { name: 'Sentencia SWITCH', linea: t.linea, children: elseNodes };
    }

    iteracion() {
        const t = this.current();
        this.advance(); // Consume while
        const exp = this.expresion();

        let cuerpo = [];
        let hasBrace = false;

        if (this.current().lexema === '{') {
            this.advance();
            hasBrace = true;
            cuerpo = this.lista_sentencias();
        } else {
            cuerpo = this.lista_sentencias(['end']);
        }

        if (hasBrace) {
            if (!this.matchLexema('}')) this.synchronize();
        } else {
            if (this.current().lexema === 'end') {
                this.advance();
            } else if (this.current().lexema === '}') {
                this.advance();
            }
        }

        return {
            name: 'Bucle WHILE',
            linea: t.linea,
            children: [
                { name: 'Condición', linea: t.linea, children: exp ? [exp] : [] },
                { name: 'Cuerpo', linea: t.linea, children: cuerpo }
            ]
        };
    }

    repeticion() {
        const t = this.current();
        this.advance(); // Consume do

        let cuerpo = [];
        let hasBrace = false;
        if (this.current().lexema === '{') {
            this.advance();
            hasBrace = true;
            cuerpo = this.lista_sentencias_do_cuerpo();
        } else {
            cuerpo = this.lista_sentencias_do_cuerpo();
        }

        if (hasBrace) {
            if (this.current().lexema === '}') {
                this.advance();
            } else {
                this.error("Se esperaba '}' antes de until o while");
            }
        } else {
            if (this.current().lexema === '}') {
                this.advance();
            }
        }

        const tTerm = this.current();
        let exp = null;
        let lineaCondicion = t.linea;
        let nombreBucle = 'Bucle DO-WHILE';

        if (this.current().lexema === 'until' || this.current().lexema === 'while') {
            if (this.current().lexema === 'until') nombreBucle = 'Bucle DO-UNTIL';
            this.advance();
            exp = this.expresion();
            lineaCondicion = tTerm.linea;
        } else {
            this.error("Se esperaba 'until' o 'while' al final del do");
            this.synchronize();
        }

        return {
            name: nombreBucle,
            linea: t.linea,
            children: [
                { name: 'Cuerpo', linea: t.linea, children: cuerpo },
                { name: 'Condición', linea: lineaCondicion, children: exp ? [exp] : [] }
            ]
        };
    }

    sent_in() {
        const t = this.current();
        this.advance(); // Consume cin
        const nodos = [];

        if (this.current().lexema === '>>') {
            while (this.current().lexema === '>>') {
                this.advance();
                const t2 = this.current();
                if (t2.tipo === 'ID') {
                    nodos.push({ name: 'Destino: ' + t2.lexema, linea: t2.linea });
                    this.advance();
                } else {
                    if (!this.panicMode) {
                        this.error("Se esperaba un identificador");
                    }
                    break;
                }
            }
        } else {
            this.error("Se esperaba '>>' despues de cin");
            this.panicMode = false;
            const t2 = this.current();
            if (t2.tipo === 'ID') {
                nodos.push({ name: 'Destino: ' + t2.lexema, linea: t2.linea });
                this.advance();
            }
        }

        if (!this.matchLexema(';')) this.synchronize();

        return {
            name: 'Entrada (cin)',
            linea: t.linea,
            children: nodos
        };
    }

    sent_in_out(type) {
        const t = this.current();
        this.advance(); // Consume cout
        const nodos = [];
        if (this.matchLexema('<<')) {
            nodos.push(this.salida());
            while (this.current().lexema === '<<') {
                this.advance();
                nodos.push(this.salida());
            }
        } else if (['ID', 'CADENA', 'NUM_ENTERO', 'NUM_REAL'].includes(this.current().tipo)) {
            this.error("Se esperaba '<<' despues de cout");
            this.panicMode = false;
            nodos.push(this.salida());
        } else {
            this.error("Se esperaba '<<' despues de cout");
            this.synchronize();
        }
        if (this.current().lexema === ';') {
            this.advance();
        }
        return {
            name: 'Salida (cout)',
            linea: t.linea,
            children: nodos
        };
    }

    salida() {
        const t = this.current();
        if (t.tipo === 'CADENA') {
            this.advance();
            return { name: 'Cadena: ' + t.lexema, linea: t.linea };
        } else {
            return this.expresion();
        }
    }

    sent_printf() {
        const t = this.current();
        this.advance(); // printf
        const args = [];
        if (this.matchLexema('(')) {
            while (this.current().tipo !== 'EOF' && this.current().lexema !== ')') {
                if (this.current().tipo === 'CADENA') {
                    const s = this.current();
                    this.advance();
                    if (this.current().lexema === ',') {
                        this.advance();
                    } else if (args.length === 0) {
                        args.push({ name: 'Cadena: ' + s.lexema, linea: s.linea });
                    }
                } else {
                    const e = this.expresion();
                    if (e) args.push(e);
                    else this.advance();
                    if (this.current().lexema === ',') this.advance();
                }
            }
            this.matchLexema(')');
        }
        this.matchLexema(';');
        return { name: 'Salida (cout)', linea: t.linea, children: args };
    }

    sent_scanf() {
        const t = this.current();
        this.advance(); // scanf
        const nodos = [];
        if (this.matchLexema('(')) {
            if (this.current().tipo === 'CADENA') this.advance();
            while (this.current().tipo !== 'EOF' && this.current().lexema !== ')') {
                if (this.current().lexema === ',' || this.current().lexema === '&') {
                    this.advance();
                    continue;
                }
                const idTok = this.current();
                if (idTok.tipo === 'ID') {
                    nodos.push({ name: 'Destino: ' + idTok.lexema, linea: idTok.linea });
                }
                this.advance();
            }
            this.matchLexema(')');
        }
        this.matchLexema(';');
        return { name: 'Entrada (cin)', linea: t.linea, children: nodos };
    }

    sent_return() {
        const t = this.current();
        this.advance(); // return
        const children = [];
        if (this.current().lexema !== ';' && this.current().tipo !== 'EOF') {
            const e = this.expresion();
            if (e) children.push(e);
        }
        this.matchLexema(';');
        return { name: 'Retornar', linea: t.linea, children };
    }

    // ---------------- PRECEDENCIA Y ASOCIATIVIDAD ----------------

    expresion() {
        return this.exp_or();
    }

    exp_or() {
        let nodo = this.exp_and();
        while (this.current().lexema === '||') {
            const t = this.current();
            this.advance();
            const der = this.exp_and();
            nodo = {
                name: 'Op Lógico (||)',
                linea: t.linea,
                children: [
                    { name: 'Izq', children: nodo ? [nodo] : [] },
                    { name: 'Der', children: der ? [der] : [] }
                ]
            };
        }
        return nodo;
    }

    exp_and() {
        let nodo = this.exp_relacional();
        while (this.current().lexema === '&&') {
            const t = this.current();
            this.advance();
            const der = this.exp_relacional();
            nodo = {
                name: 'Op Lógico (&&)',
                linea: t.linea,
                children: [
                    { name: 'Izq', children: nodo ? [nodo] : [] },
                    { name: 'Der', children: der ? [der] : [] }
                ]
            };
        }
        return nodo;
    }

    exp_relacional() {
        let nodo = this.expresion_simple();
        if (['<', '<=', '>', '>=', '==', '!='].includes(this.current().lexema)) {
            const t = this.current();
            this.advance();
            const der = this.expresion_simple();
            return {
                name: 'Operación Relacional (' + t.lexema + ')',
                linea: t.linea,
                children: [
                    { name: 'Izq', children: nodo ? [nodo] : [] },
                    { name: 'Der', children: der ? [der] : [] }
                ]
            };
        }
        return nodo;
    }

    expresion_simple() {
        let nodo = this.termino();
        while (['+', '-'].includes(this.current().lexema)) {
            const t = this.current();
            this.advance();
            const der = this.termino();
            nodo = {
                name: 'Operación Aditiva (' + t.lexema + ')',
                linea: t.linea,
                children: [
                    { name: 'Izq', children: nodo ? [nodo] : [] },
                    { name: 'Der', children: der ? [der] : [] }
                ]
            };
        }
        return nodo;
    }

    termino() {
        let nodo = this.factor();
        while (['*', '/', '%'].includes(this.current().lexema)) {
            const t = this.current();
            this.advance();
            const der = this.factor();
            nodo = {
                name: 'Operación Multiplicativa (' + t.lexema + ')',
                linea: t.linea,
                children: [
                    { name: 'Izq', children: nodo ? [nodo] : [] },
                    { name: 'Der', children: der ? [der] : [] }
                ]
            };
        }
        return nodo;
    }

    factor() {
        let nodo = this.unaria();
        if (this.current().lexema === '^') {
            const t = this.current();
            this.advance();
            const der = this.factor(); // Llamada recursiva para asociatividad derecha
            nodo = {
                name: 'Potencia (^)',
                linea: t.linea,
                children: [
                    { name: 'Base', children: nodo ? [nodo] : [] },
                    { name: 'Exponente', children: der ? [der] : [] }
                ]
            };
        }
        return nodo;
    }

    unaria() {
        const t = this.current();
        if (['!', '-', '+', '++', '--'].includes(t.lexema)) {
            this.advance();
            const nodo = this.unaria();
            return {
                name: 'Op Unaria (' + t.lexema + ')',
                linea: t.linea,
                children: nodo ? [nodo] : []
            };
        }
        return this.componente();
    }

    componente() {
        const t = this.current();

        if (t.lexema === '(' && this.pos + 2 < this.total && ['float', 'real', 'double', 'int'].includes(this.tokens[this.pos + 1].lexema) && this.tokens[this.pos + 2].lexema === ')') {
            const target = this.tokens[this.pos + 1].lexema === 'int' ? 'int' : 'float';
            this.advance(); this.advance(); this.advance();
            const inner = this.unaria();
            return {
                name: `Conversión (${target})`,
                linea: t.linea,
                children: inner ? [inner] : []
            };
        }

        if (['float', 'real', 'double', 'int'].includes(t.lexema) && this.pos + 1 < this.total && this.tokens[this.pos + 1].lexema === '(') {
            const target = t.lexema === 'int' ? 'int' : 'float';
            this.advance(); this.advance();
            const inner = this.expresion();
            if (!this.matchLexema(')')) this.synchronize();
            return {
                name: `Conversión (${target})`,
                linea: t.linea,
                children: inner ? [inner] : []
            };
        }

        if (t.lexema === '(') {
            this.advance();
            const exp = this.expresion();
            if (!this.matchLexema(')')) this.synchronize();
            return {
                name: 'Agrupación ( )',
                linea: t.linea,
                children: exp ? [exp] : []
            };
        } else if (t.tipo === 'NUM_ENTERO' || t.tipo === 'NUM_REAL') {
            this.advance();
            return { name: 'Número: ' + t.lexema, linea: t.linea };
        } else if (['true', 'false'].includes(t.lexema)) {
            this.advance();
            return { name: 'Booleano: ' + t.lexema, linea: t.linea };
        } else if (t.tipo === 'ID') {
            this.advance();
            return { name: 'Identificador: ' + t.lexema, linea: t.linea };
        }

        this.error(`Se esperaba un componente válido. Se encontró '${t.lexema}'`);
        return null;
    }
}

if (typeof window !== 'undefined') {
    window.Parser = Parser;
}
