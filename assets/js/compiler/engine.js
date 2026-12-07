/**
 * IDE Indómito - Motor Unificado del Compilador (Frontend & WebAssembly Ready)
 * Orquesta todas las fases del compilador (C, TINY, Python, HTML) y las 5 unidades del programa.
 */
let wasmInitPromise = null;
let wasmModule = null;
let wasmLoadAttempted = false;
let wasmFailed = false;

const _compilerScriptSrc = (typeof document !== 'undefined' && document.currentScript && document.currentScript.src)
    ? document.currentScript.src
    : (typeof window !== 'undefined' && window.location ? window.location.href : '');
const _compilerBaseUrl = _compilerScriptSrc
    ? new URL('.', _compilerScriptSrc).href
    : './assets/js/compiler/';

const CompilerEngine = {
    async initWasm() {
        if (wasmFailed) return null;
        if (typeof window !== 'undefined' && window.location && window.location.protocol === 'file:') {
            wasmFailed = true;
            if (typeof document !== 'undefined') {
                const st = document.getElementById('status_msg');
                if (st) st.textContent = '⚠ Modo JS (abre con servidor HTTP para WASM)';
            }
            return null;
        }

        if (!wasmInitPromise && !wasmLoadAttempted) {
            wasmLoadAttempted = true;
            const jsUrl = new URL('dist/ide_indomito_compiler.js?v=20261207_3', _compilerBaseUrl).href;
            const wasmUrl = new URL('dist/ide_indomito_compiler_bg.wasm?v=20261207_3', _compilerBaseUrl).href;

            wasmInitPromise = import(jsUrl)
                .then(async (module) => {
                    await module.default({ module_or_path: wasmUrl });
                    wasmModule = module;
                    if (typeof document !== 'undefined') {
                        const st = document.getElementById('status_msg');
                        if (st) st.textContent = '⚡ Motor WebAssembly (Rust) Activo';
                    }
                    return wasmModule;
                })
                .catch((err) => {
                    console.warn("WASM no disponible, operando con motor nativo JS:", err);
                    wasmFailed = true;
                    if (typeof document !== 'undefined') {
                        const st = document.getElementById('status_msg');
                        if (st) st.textContent = '⚠ Modo JS (abre con servidor HTTP para WASM)';
                    }
                    return null;
                });
        }
        return wasmInitPromise;
    },

    getLang(lenguaje) {
        if (lenguaje) return lenguaje;
        if (typeof LanguageMode !== 'undefined') return LanguageMode.getMode();
        return 'c';
    },

    async ensureWasm() {
        if (!wasmFailed) {
            try {
                await this.initWasm();
            } catch (e) {
                wasmFailed = true;
            }
        }
        return wasmModule;
    },

    async compilar(fase, codigoFuente, lenguaje = null, inputs = []) {
        if (typeof codigoFuente !== 'string') codigoFuente = '';
        const lang = this.getLang(lenguaje);
        await this.ensureWasm();

        switch (fase) {
            case 'lexico':
                if (wasmModule && typeof wasmModule.analizar_lexico_lang === 'function') {
                    try { return wasmModule.analizar_lexico_lang(codigoFuente, lang); } catch (e) { console.warn(e); }
                }
                return Lexer.analizar(codigoFuente);

            case 'sintactico':
                if (wasmModule && typeof wasmModule.analizar_sintactico_lang === 'function') {
                    try { return wasmModule.analizar_sintactico_lang(codigoFuente, lang); } catch (e) { console.warn(e); }
                }
                {
                    const lexResult = Lexer.analizar(codigoFuente);
                    return new Parser(lexResult.tokens).parse();
                }

            case 'semantico':
                if (wasmModule && typeof wasmModule.analizar_semantico_lang === 'function') {
                    try { return wasmModule.analizar_semantico_lang(codigoFuente, lang); } catch (e) { console.warn(e); }
                }
                {
                    const lexResult = Lexer.analizar(codigoFuente);
                    const astResult = new Parser(lexResult.tokens).parse();
                    return SemanticAnalyzer.analizar(codigoFuente, astResult);
                }

            case 'simbolos':
                if (wasmModule && typeof wasmModule.generar_simbolos_lang === 'function') {
                    try { return wasmModule.generar_simbolos_lang(codigoFuente, lang); } catch (e) { console.warn(e); }
                }
                {
                    const lexResult = Lexer.analizar(codigoFuente);
                    const astResult = new Parser(lexResult.tokens).parse();
                    return SymbolTableGenerator.generar(codigoFuente, astResult);
                }

            case 'intermedio':
                if (wasmModule && typeof wasmModule.generar_intermedio_avanzado === 'function') {
                    try { return wasmModule.generar_intermedio_avanzado(codigoFuente, lang); } catch (e) { console.warn(e); }
                }
                if (wasmModule && typeof wasmModule.generar_intermedio_lang === 'function') {
                    try { return wasmModule.generar_intermedio_lang(codigoFuente, lang); } catch (e) { console.warn(e); }
                }
                return IntermediateCodeGenerator.generar(codigoFuente);

            case 'optimizacion':
                if (wasmModule && typeof wasmModule.optimizar_codigo === 'function') {
                    try {
                        const opt = wasmModule.optimizar_codigo(codigoFuente, lang);
                        const tm = typeof wasmModule.generar_codigo_tm === 'function'
                            ? wasmModule.generar_codigo_tm(codigoFuente, lang)
                            : null;
                        return { opt, tm };
                    } catch (e) {
                        console.warn(e);
                    }
                }
                return { opt: null, tm: null };

            case 'ejecucion': {
                let tmRes = null;
                if (lang !== 'html' && wasmModule && typeof wasmModule.generar_codigo_tm === 'function') {
                    try {
                        tmRes = wasmModule.generar_codigo_tm(codigoFuente, lang);
                    } catch (e) {
                        console.warn(e);
                    }
                }
                if (lang === 'html') {
                    return { mode: 'html', html: codigoFuente, output: '--- VISTA PREVIA HTML ---' };
                }
                if (tmRes && tmRes.success && typeof TinyMachineVM !== 'undefined') {
                    const state = TinyMachineVM.runAll(tmRes.codigo_tm, tmRes.mapa_memoria || [], inputs);
                    let out = '--- EJECUCIÓN EN MÁQUINA VIRTUAL TM ---\n';
                    if (state.outputs.length > 0) {
                        state.outputs.forEach(v => { out += `[Salida OUT]: ${v}\n`; });
                    } else {
                        out += 'Programa ejecutado sin salidas OUT.\n';
                    }
                    if (state.error) out += `\n${state.error}\n`;
                    else out += `\n> HALT alcanzado en ${state.steps} ciclos.\n`;
                    return { mode: 'tm', success: !state.error, output: out, tmCode: tmRes.codigo_tm, mapaMemoria: tmRes.mapa_memoria, state };
                }
                return VirtualMachine.ejecutar(codigoFuente, lang, inputs);
            }

            case 'paradigmas':
                return { success: true };

            default:
                return `Error: Fase del compilador '${fase}' no encontrada.`;
        }
    },

    generarTM(codigoFuente, lenguaje = null) {
        const lang = this.getLang(lenguaje);
        if (wasmModule && typeof wasmModule.generar_codigo_tm === 'function') {
            return wasmModule.generar_codigo_tm(codigoFuente, lang);
        }
        return null;
    }
};

if (typeof window !== 'undefined') {
    window.CompilerEngine = CompilerEngine;
}
