/**
 * IDE Indómito - Máquina Virtual TM (Tiny Machine - Kenneth C. Louden)
 * Ejecuta código objeto .tm con memoria de instrucciones (iMem),
 * memoria de datos (dMem), 8 registros (R0..R7, PC=R7), ejecución completa y paso a paso.
 */
const TinyMachineVM = {
    IADDR_SIZE: 1024,
    DADDR_SIZE: 1024,
    NO_REGS: 8,
    PC_REG: 7,
    MAX_STEPS: 50000,

    state: null,

    parseTmCode(codigoTm) {
        const iMem = new Array(this.IADDR_SIZE).fill(null);
        const lines = String(codigoTm || '').split('\n');
        let maxLoc = -1;

        for (const raw of lines) {
            const noComment = raw.split('*')[0].trim();
            if (!noComment) continue;

            const m = noComment.match(/^(\d+)\s*:\s*([A-Za-z]+)\s+(-?\d+)\s*,\s*(-?\d+)\s*(?:,|\()\s*(-?\d+)\s*\)?/);
            if (!m) continue;

            const loc = parseInt(m[1], 10);
            const op = m[2].toUpperCase();
            const arg1 = parseInt(m[3], 10);
            const arg2 = parseInt(m[4], 10);
            const arg3 = parseInt(m[5], 10);

            if (loc >= 0 && loc < this.IADDR_SIZE) {
                iMem[loc] = { loc, op, arg1, arg2, arg3, raw: raw.trim() };
                if (loc > maxLoc) maxLoc = loc;
            }
        }
        return { iMem, count: maxLoc + 1 };
    },

    init(codigoTm, mapaMemoria = [], inputs = []) {
        const { iMem, count } = this.parseTmCode(codigoTm);
        const dMem = new Array(this.DADDR_SIZE).fill(0);
        dMem[0] = this.DADDR_SIZE - 1;
        const reg = new Array(this.NO_REGS).fill(0);

        this.state = {
            iMem,
            instCount: count,
            dMem,
            reg,
            mapaMemoria: Array.isArray(mapaMemoria) ? mapaMemoria : [],
            inputs: Array.isArray(inputs) ? [...inputs] : [],
            inputIndex: 0,
            emptyInCount: 0,
            outputs: [],
            logs: [],
            halted: false,
            error: null,
            steps: 0
        };
        return this.state;
    },

    step() {
        const s = this.state;
        if (!s || s.halted || s.error) return s;

        if (s.steps >= this.MAX_STEPS) {
            s.error = `Límite de seguridad alcanzado (${this.MAX_STEPS} ciclos). Posible bucle infinito.`;
            s.halted = true;
            return s;
        }

        const pc = s.reg[this.PC_REG];
        if (pc < 0 || pc >= this.IADDR_SIZE || !s.iMem[pc]) {
            s.error = `Error IMEM: dirección de instrucción inválida (${pc}).`;
            s.halted = true;
            return s;
        }

        const inst = s.iMem[pc];
        s.reg[this.PC_REG] = pc + 1;
        s.steps += 1;

        const r = inst.arg1;
        const d = inst.arg2;
        const t = inst.arg3;
        const m = d + s.reg[t];

        switch (inst.op) {
            case 'HALT':
                s.halted = true;
                s.logs.push(`[PC=${pc}] HALT -> Ejecución finalizada.`);
                break;
            case 'IN': {
                let val = 0;
                if (s.inputIndex < s.inputs.length) {
                    val = parseInt(s.inputs[s.inputIndex++], 10) || 0;
                    s.logs.push(`[PC=${pc}] IN R${r} <- ${val}`);
                } else {
                    s.emptyInCount += 1;
                    if (s.emptyInCount > 3) {
                        s.error = 'Ejecución detenida: el programa pidió más entradas (IN) de las proporcionadas.';
                        s.halted = true;
                        break;
                    }
                    s.logs.push(`[PC=${pc}] IN R${r} <- 0 (sin entrada; agrega valores en el campo 'Entradas')`);
                }
                s.reg[r] = val;
                break;
            }
            case 'OUT':
                s.outputs.push(s.reg[r]);
                s.logs.push(`[PC=${pc}] OUT R${r} -> ${s.reg[r]}`);
                break;
            case 'ADD':
                s.reg[r] = (s.reg[d] + s.reg[t]) | 0;
                break;
            case 'SUB':
                s.reg[r] = (s.reg[d] - s.reg[t]) | 0;
                break;
            case 'MUL':
                s.reg[r] = Math.imul(s.reg[d], s.reg[t]);
                break;
            case 'DIV':
                if (s.reg[t] === 0) {
                    s.error = 'Error ZERODIVIDE: división entre cero.';
                    s.halted = true;
                } else {
                    s.reg[r] = Math.trunc(s.reg[d] / s.reg[t]);
                }
                break;
            case 'LD':
                if (m < 0 || m >= this.DADDR_SIZE) {
                    s.error = `Error DMEM en LD: dirección ${m} fuera de rango.`;
                    s.halted = true;
                } else {
                    s.reg[r] = s.dMem[m];
                }
                break;
            case 'ST':
                if (m < 0 || m >= this.DADDR_SIZE) {
                    s.error = `Error DMEM en ST: dirección ${m} fuera de rango.`;
                    s.halted = true;
                } else {
                    s.dMem[m] = s.reg[r];
                }
                break;
            case 'LDA':
                s.reg[r] = m;
                break;
            case 'LDC':
                s.reg[r] = d;
                break;
            case 'JLT':
                if (s.reg[r] < 0) s.reg[this.PC_REG] = m;
                break;
            case 'JLE':
                if (s.reg[r] <= 0) s.reg[this.PC_REG] = m;
                break;
            case 'JGT':
                if (s.reg[r] > 0) s.reg[this.PC_REG] = m;
                break;
            case 'JGE':
                if (s.reg[r] >= 0) s.reg[this.PC_REG] = m;
                break;
            case 'JEQ':
                if (s.reg[r] === 0) s.reg[this.PC_REG] = m;
                break;
            case 'JNE':
                if (s.reg[r] !== 0) s.reg[this.PC_REG] = m;
                break;
            default:
                s.error = `Instrucción TM desconocida: ${inst.op}`;
                s.halted = true;
        }
        return s;
    },

    runAll(codigoTm, mapaMemoria = [], inputs = []) {
        this.init(codigoTm, mapaMemoria, inputs);
        while (!this.state.halted && !this.state.error) {
            this.step();
        }
        return this.state;
    }
};

const VirtualMachine = {
    ejecutar(codigo, lenguaje = 'c', inputs = []) {
        if (typeof codigo !== 'string') codigo = '';
        if (lenguaje === 'html') {
            return {
                mode: 'html',
                html: codigo,
                output: '--- VISTA PREVIA HTML RENDERIZADA ---'
            };
        }

        if (typeof CompilerEngine !== 'undefined' && typeof CompilerEngine.generarTM === 'function') {
            const tmRes = CompilerEngine.generarTM(codigo, lenguaje);
            if (!tmRes || !tmRes.success) {
                return {
                    mode: 'tm',
                    success: false,
                    output: (tmRes && tmRes.codigo_tm) || 'Error: no se pudo generar código objeto .tm.',
                    state: null
                };
            }
            const state = TinyMachineVM.runAll(tmRes.codigo_tm, tmRes.mapa_memoria || [], inputs);
            let out = '--- EJECUCIÓN EN MÁQUINA VIRTUAL TM ---\n';
            if (state.outputs.length > 0) {
                state.outputs.forEach(v => {
                    out += `[Salida OUT]: ${v}\n`;
                });
            } else {
                out += 'Programa ejecutado sin salidas OUT.\n';
            }
            if (state.error) {
                out += `\n${state.error}\n`;
            } else {
                out += `\n> HALT alcanzado en ${state.steps} ciclos.\n`;
            }
            return {
                mode: 'tm',
                success: !state.error,
                output: out,
                tmCode: tmRes.codigo_tm,
                state
            };
        }

        return {
            mode: 'tm',
            success: false,
            output: 'Error: CompilerEngine.generarTM no disponible.',
            state: null
        };
    }
};

if (typeof window !== 'undefined') {
    window.TinyMachineVM = TinyMachineVM;
    window.VirtualMachine = VirtualMachine;
}
if (typeof module !== 'undefined' && module.exports) {
    module.exports = { TinyMachineVM, VirtualMachine };
}
