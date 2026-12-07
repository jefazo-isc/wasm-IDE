/**
 * IDE Indómito - Simulador de Ambientes para el Momento de Ejecución (Unidad III)
 * Cubre: Almacenamiento Estático, Pila / Registros de Activación, Montículo (Heap) y Recolección de Basura.
 */
const RuntimeEnvSimulator = {
    stackFrames: [],
    heapBlocks: [
        { id: 'obj1', size: 32, marked: true, reachable: true, label: 'NodoA' },
        { id: 'obj2', size: 64, marked: false, reachable: false, label: 'Temp_Huerfano' },
        { id: 'obj3', size: 48, marked: true, reachable: true, label: 'ArregloDatos' },
        { id: 'obj4', size: 16, marked: false, reachable: false, label: 'BufferSinRef' }
    ],
    nextObjId: 5,

    simularRecursionFactorial(n = 4) {
        const val = Math.max(1, Math.min(8, parseInt(n, 10) || 4));
        const steps = [];
        const stack = [];

        function pushFrame(k, retAddr) {
            stack.push({
                nombre: `factorial(n=${k})`,
                parametro: `n = ${k}`,
                enlaceControl: stack.length > 0 ? stack[stack.length - 1].nombre : 'main (base)',
                enlaceAcceso: 'main (global)',
                dirRetorno: retAddr,
                local: `res = ?`
            });
            steps.push({
                accion: `Llamada factorial(${k}) -> Push Registro de Activación`,
                frames: stack.map(f => ({ ...f }))
            });
            let res;
            if (k <= 1) {
                res = 1;
            } else {
                res = k * pushFrame(k - 1, `L_ret_${k}`);
            }
            stack[stack.length - 1].local = `res = ${res}`;
            steps.push({
                accion: `Retorno de factorial(${k}) = ${res} -> Pop Registro de Activación`,
                frames: stack.map(f => ({ ...f }))
            });
            stack.pop();
            return res;
        }

        pushFrame(val, 'halt');
        return steps;
    },

    resetHeap() {
        this.heapBlocks = [
            { id: 'obj1', size: 32, marked: true, reachable: true, label: 'NodoA' },
            { id: 'obj2', size: 64, marked: false, reachable: false, label: 'Temp_Huerfano' },
            { id: 'obj3', size: 48, marked: true, reachable: true, label: 'ArregloDatos' },
            { id: 'obj4', size: 16, marked: false, reachable: false, label: 'BufferSinRef' }
        ];
        this.nextObjId = 5;
        return this.heapBlocks;
    },

    asignarObjeto(label, size = 32, reachable = true) {
        return this.asignarHeap(label, size, reachable);
    },

    asignarHeap(label = 'Objeto', size = 32, reachable = true) {
        this.heapBlocks.push({
            id: `obj${this.nextObjId++}`,
            size,
            marked: false,
            reachable,
            label
        });
        return this.heapBlocks;
    },

    ejecutarMarkAndSweep() {
        const log = [];
        // Fase 1: Mark
        this.heapBlocks.forEach(b => {
            b.marked = b.reachable;
            log.push(`Mark: ${b.id} (${b.label}) -> ${b.marked ? 'ALCANZABLE (Marcado)' : 'NO ALCANZABLE'}`);
        });
        // Fase 2: Sweep
        const antes = this.heapBlocks.length;
        this.heapBlocks = this.heapBlocks.filter(b => {
            if (!b.marked) {
                log.push(`Sweep: Liberado ${b.id} (${b.label}, ${b.size} bytes)`);
                return false;
            }
            b.marked = false;
            return true;
        });
        log.push(`GC finalizado: ${antes - this.heapBlocks.length} bloque(s) recolectados.`);
        return { blocks: this.heapBlocks, log };
    }
};

if (typeof window !== 'undefined') {
    window.RuntimeEnvSimulator = RuntimeEnvSimulator;
}
