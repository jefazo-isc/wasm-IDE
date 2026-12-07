// ==========================================================================
// IDE INDÓMITO - PANELES Y VISUALIZADORES DEL COMPILADOR
// ==========================================================================

function getLexicalClass(tipo) {
    if (tipo === 'EOF') return 'badge-default';
    if (tipo.includes('ERR')) return 'badge-error';
    switch (tipo) {
        case 'RESERVADA':
        case 'CONSTANTE': return 'badge-keyword';
        case 'ID':
        case 'SIGIL_INSTANCIA':
        case 'SIGIL_CLASE':
        case 'SIGIL_GLOBAL':
        case 'TAG_OPEN':
        case 'TAG_CLOSE':
        case 'TAG_SELF': return 'badge-id';
        case 'NUM_REAL':
        case 'NUM_ENTERO':
        case 'RANGO': return 'badge-number';
        case 'CADENA':
        case 'CARACTER':
        case 'SIMBOLO_RUBY':
        case 'TEXT': return 'badge-string';
        case 'COM_MULTI':
        case 'COM_SIMPLE':
        case 'DOCTYPE': return 'badge-comment';
        case 'OP_RELACIONAL':
        case 'OP_LOGICO':
        case 'OP_ARITMETICO':
        case 'ASIGNACION': return 'badge-operator';
        default: return 'badge-default';
    }
}

let autoCompileTimer = null;
let ultimoCodigoCompilado = { sintactico: null, semantico: null, lexico: null, simbolos: null, intermedio: null, optimizacion: null, paradigmas: null };

function resetearUltimoCodigoCompilado() {
    ultimoCodigoCompilado = { sintactico: null, semantico: null, lexico: null, simbolos: null, intermedio: null, optimizacion: null, paradigmas: null };
}

function autoCompilarEnTiempoReal() {
    clearTimeout(autoCompileTimer);
    autoCompileTimer = setTimeout(() => {
        // Encontrar qué pestaña de la derecha está activa
        const tabActiva = document.querySelector('.right-panels .tab.active');
        let faseActiva = 'sintactico';
        if (tabActiva) {
            const match = tabActiva.getAttribute('onclick') || '';
            const m = match.match(/showRightPanel\(event,\s*['"]([^'"]+)['"]\)/) || match.match(/compilarFase\(['"]([^'"]+)['"]\)/);
            if (m && m[1]) {
                faseActiva = m[1];
            }
        }
        if (faseActiva === 'ejecucion') return;
        compilarFase(faseActiva, true);
    }, 450);
}

function toggleExpandirArbol(containerId, btn) {
    const cont = document.getElementById(containerId);
    if (!cont) return;
    const detailsList = cont.querySelectorAll('details');
    if (detailsList.length === 0) return;

    const estaExpandido = btn.dataset.expandido === "true";
    detailsList.forEach(d => {
        d.open = !estaExpandido;
    });

    if (estaExpandido) {
        btn.dataset.expandido = "false";
        btn.innerHTML = '<i data-lucide="chevrons-down" style="width:14px; height:14px;"></i> Expandir Todo';
    } else {
        btn.dataset.expandido = "true";
        btn.innerHTML = '<i data-lucide="chevrons-up" style="width:14px; height:14px;"></i> Colapsar Todo';
    }
    setTimeout(() => { if (window.lucide) lucide.createIcons(); }, 10);
}

/**
 * Actualiza el árbol AST aplicando una transición elegante si hubo nodos eliminados
 * o si la estructura se corrigió tras borrar o modificar líneas.
 */
function actualizarArbolConAnimacion(container, nuevoHTML, nuevoArbol) {
    if (!container) return;

    const arbolViejo = container.querySelector('.ast-tree');
    // Si no había árbol antes o si el nuevo contenido no es un árbol, actualizar directamente
    if (!arbolViejo || !nuevoHTML.includes('ast-tree')) {
        container.innerHTML = nuevoHTML;
        return;
    }

    // Extraer todas las líneas presentes en el nuevo árbol
    const nuevasLineas = new Set();
    function extraerLineas(n) {
        if (!n) return;
        if (n.linea) nuevasLineas.add(parseInt(n.linea, 10));
        if (n.children && n.children.length > 0) {
            n.children.forEach(extraerLineas);
        }
    }
    if (nuevoArbol) extraerLineas(nuevoArbol);

    // Buscar elementos en el árbol actual cuyas líneas ya no existan
    const nodosActuales = arbolViejo.querySelectorAll('[data-linea]');
    const nodosAEliminar = [];

    nodosActuales.forEach(el => {
        const l = parseInt(el.getAttribute('data-linea'), 10);
        if (l && !nuevasLineas.has(l)) {
            const li = el.closest('li');
            if (li && !nodosAEliminar.includes(li)) {
                nodosAEliminar.push(li);
            }
        }
    });

    // Guardar el estado de apertura de las carpetas que el usuario haya expandido o colapsado
    const estadoCarpetas = new Map();
    arbolViejo.querySelectorAll('details').forEach(d => {
        const sum = d.querySelector(':scope > summary');
        if (sum) {
            const key = (sum.getAttribute('data-linea') || '') + '::' + sum.textContent.trim();
            estadoCarpetas.set(key, d.open);
        }
    });

    const aplicarNuevoArbol = () => {
        container.innerHTML = nuevoHTML;
        const arbolNuevo = container.querySelector('.ast-tree');
        if (arbolNuevo) {
            arbolNuevo.classList.add('tree-correcting');
            // Restaurar estado de carpetas si existía previamente
            arbolNuevo.querySelectorAll('details').forEach(d => {
                const sum = d.querySelector(':scope > summary');
                if (sum) {
                    const key = (sum.getAttribute('data-linea') || '') + '::' + sum.textContent.trim();
                    if (estadoCarpetas.has(key)) {
                        d.open = estadoCarpetas.get(key);
                    }
                }
            });
        }
        if (typeof window.updateActiveLine === 'function') {
            window.updateActiveLine();
        }
    };

    if (nodosAEliminar.length > 0) {
        // Animar la salida sutil y elegante de los nodos eliminados
        nodosAEliminar.forEach(li => li.classList.add('node-deleting'));
        setTimeout(aplicarNuevoArbol, 320);
    } else {
        aplicarNuevoArbol();
    }
}

async function compilarFase(fase, esTiempoReal = false) {
    const editorEl = (window.DOM && window.DOM.editor) ? window.DOM.editor : document.getElementById('editor');
    const codigoFuente = editorEl ? editorEl.value : '';

    // Si es tiempo real y el código no cambió para esta fase, omitir render innecesario
    if (esTiempoReal && ultimoCodigoCompilado[fase] === codigoFuente) {
        return;
    }
    ultimoCodigoCompilado[fase] = codigoFuente;

    if (!esTiempoReal) {
        document.querySelectorAll('.right-content').forEach(el => el.classList.add('oculto'));
        document.querySelectorAll('.right-panels .tab').forEach(el => el.classList.remove('active'));
    }

    const panelActivo = document.getElementById('panel_' + fase);
    const tabActivo = document.querySelector(`.right-panels .tab[onclick*="${fase}"]`);

    if (panelActivo && !esTiempoReal) panelActivo.classList.remove('oculto');
    if (tabActivo && !esTiempoReal) tabActivo.classList.add('active');

    try {
        if (typeof CompilerEngine === 'undefined') {
            if (panelActivo) panelActivo.textContent = "Error: El motor del compilador no está cargado.";
            return;
        }

        const inputsTM = (fase === 'ejecucion' && typeof leerEntradasTM === 'function') ? leerEntradasTM() : [];
        const res = await CompilerEngine.compilar(fase, codigoFuente, null, inputsTM);

        if (fase === 'lexico') {
            const data = res;

            let tablaHTML = `
                <div class="panel-header-sticky">
                    <div style="font-size: 11px; color: var(--text-muted);">Clic en una fila para ir al código</div>
                    <button class="btn-reload" onclick="compilarFase('lexico')" title="Refrescar" style="padding: 3px 8px;"><i data-lucide="refresh-cw" style="width:14px; height:14px;"></i></button>
                </div>
                <div class="table-container">
                    <table class="lexical-table">
                        <thead>
                            <tr><th>Línea</th><th>Col</th><th>Tipo</th><th>Lexema</th></tr>
                        </thead>
                        <tbody>
            `;

            data.tokens.forEach(tok => {
                const cssClass = getLexicalClass(tok.tipo);
                const safeLexema = tok.lexema.replace(/</g, '&lt;').replace(/>/g, '&gt;');
                tablaHTML += `
                    <tr class="rgb-table-row" onclick="irALinea(${tok.linea})">
                        <td>${tok.linea}</td>
                        <td>${tok.col}</td>
                        <td><span class="badge-tipo ${cssClass}">${tok.tipo}</span></td>
                        <td class="lexema-cell">${safeLexema}</td>
                    </tr>
                `;
            });

            tablaHTML += `</tbody></table></div>`;
            if (panelActivo) panelActivo.innerHTML = tablaHTML;

            const panelErrores = document.getElementById('panel_err_lex');
            if (panelErrores) {
                if (data.errores.length === 0) {
                    panelErrores.innerHTML = '<div class="success-log"><i data-lucide="check-circle" style="width:16px; height:16px; margin-right:5px; vertical-align:middle;"></i> Análisis léxico completado sin errores.</div>';
                } else {
                    panelErrores.innerHTML = data.errores.map(err => {
                        const safeLex = err.lexema.replace(/</g, '&lt;').replace(/>/g, '&gt;');
                        return `<div class="interactive-log-line error-log" onclick="irALinea(${err.linea})">Ln ${err.linea} Col ${err.col} | ${err.tipo} | ${err.msg}: <b>${safeLex}</b></div>`;
                    }).join('');

                    document.querySelectorAll('.bottom-panels .tab').forEach(el => el.classList.remove('active'));
                    document.querySelectorAll('.bottom-content').forEach(el => el.classList.add('oculto'));
                    panelErrores.classList.remove('oculto');
                    document.querySelector(`.bottom-panels .tab[onclick*="err_lex"]`)?.classList.add('active');
                }
            }
        } else if (fase === 'sintactico') {
            const data = res;
            window.lastSintacticoData = data;

            function renderTreeTextual(node, esRaiz = true) {
                if (!node) return '';
                const clickEvent = node.linea ? `onclick="irALinea(${node.linea}); event.stopPropagation();"` : "";
                const dataLineaAttr = node.linea ? `data-linea="${node.linea}"` : "";
                
                if (!node.children || node.children.length === 0) {
                    return `<li ${clickEvent}><span class="leaf-node" ${dataLineaAttr}>📄 ${node.name}</span></li>`;
                }
                
                const atributoAbierto = esRaiz ? 'open' : '';
                let html = `<li>
                    <details ${atributoAbierto}>
                        <summary class="parent-node" ${clickEvent} ${dataLineaAttr}><span class="tree-arrow">▶</span><span class="folder-icon">📁</span> ${node.name}</summary>
                        <ul>`;
                node.children.forEach(child => {
                    html += renderTreeTextual(child, false);
                });
                html += `</ul></details></li>`;
                return html;
            }

            let folderContainer = document.getElementById('folder_tree_container');
            if (!folderContainer || !panelActivo.querySelector('#folder_tree_container')) {
                let html = `
                    <div class="panel-header-sticky" style="display: flex; justify-content: space-between; align-items: center;">
                        <div style="font-size: 11px; color: var(--text-muted);" id="sintactico_hint">Árbol Sintáctico (Carpetas anidadas - Clic para colapsar o ir a línea)</div>
                        <div style="display: flex; gap: 5px;">
                            <button class="btn-reload" onclick="toggleExpandirArbol('folder_tree_container', this)" data-expandido="false" title="Expandir o Colapsar Todo" style="padding: 3px 8px; display:flex; align-items:center; gap:3px;"><i data-lucide="chevrons-down" style="width:14px; height:14px;"></i> Expandir Todo</button>
                            <button class="btn-reload" onclick="exportarSintactico()" title="Exportar JSON" style="padding: 3px 8px; display:flex; align-items:center; gap:3px;"><i data-lucide="download" style="width:14px; height:14px;"></i> Exportar</button>
                        </div>
                    </div>
                    <div id="folder_tree_container" style="width: 100%; height: calc(100% - 50px); overflow: auto; padding: 15px; font-family: var(--font-mono); font-size: 14px; display: block;"></div>
                `;
                if (panelActivo) panelActivo.innerHTML = html;
                folderContainer = document.getElementById('folder_tree_container');
            }

            const arbolParaMostrar = data.tree;

            if (folderContainer) {
                if (arbolParaMostrar && arbolParaMostrar.children && arbolParaMostrar.children.length > 0) {
                    actualizarArbolConAnimacion(folderContainer, '<ul class="ast-tree">' + renderTreeTextual(arbolParaMostrar, true) + '</ul>', arbolParaMostrar);
                } else if (data.errores && data.errores.length > 0) {
                    folderContainer.innerHTML = `
                        <div style="display: flex; flex-direction: column; align-items: center; justify-content: center; height: 100%; gap: 15px; color: var(--text-muted); text-align: center; padding: 20px;">
                            <i data-lucide="alert-triangle" style="width: 48px; height: 48px; color: #ff6b6b;"></i>
                            <div style="font-size: 16px; font-weight: bold; color: var(--text-primary);">No se pudo generar el árbol sintáctico</div>
                            <div style="font-size: 12px; max-width: 400px;">El análisis encontró errores que impiden construir el árbol. Corrige los errores e intenta de nuevo.</div>
                            <div style="text-align: left; width: 100%; max-width: 500px; margin-top: 10px;">
                                ${data.errores.map(err => `<div class="interactive-log-line error-log" onclick="irALinea(${err.linea})" style="margin-bottom: 4px; padding: 6px 10px; border-radius: 4px; background: rgba(255,80,80,0.08); border-left: 3px solid #ff6b6b; cursor: pointer; font-family: var(--font-mono); font-size: 12px;"><strong>Ln ${err.linea}</strong> | ${err.msg}</div>`).join('')}
                            </div>
                        </div>
                    `;
                } else if (arbolParaMostrar) {
                    actualizarArbolConAnimacion(folderContainer, '<ul class="ast-tree">' + renderTreeTextual(arbolParaMostrar, true) + '</ul>', arbolParaMostrar);
                }
            }

            const panelErrores = document.getElementById('panel_err_sin');
            if (panelErrores) {
                if (data.errores.length === 0) {
                    panelErrores.innerHTML = '<div class="success-log"><i data-lucide="check-circle" style="width:16px; height:16px; margin-right:5px; vertical-align:middle;"></i> Análisis sintáctico completado sin errores.</div>';
                    window.sintacticoErrores = [];
                } else {
                    window.sintacticoErrores = data.errores;
                    panelErrores.innerHTML = data.errores.map(err => {
                        return `<div class="interactive-log-line error-log" onclick="irALinea(${err.linea})">Ln ${err.linea} | ${err.msg}</div>`;
                    }).join('');

                    if (typeof window.actualizarSubrayadoErrores === 'function') {
                        window.actualizarSubrayadoErrores();
                    }

                    if (!esTiempoReal) {
                        document.querySelectorAll('.bottom-panels .tab').forEach(el => el.classList.remove('active'));
                        document.querySelectorAll('.bottom-content').forEach(el => el.classList.add('oculto'));
                        panelErrores.classList.remove('oculto');
                        document.querySelector(`.bottom-panels .tab[onclick*="err_sin"]`)?.classList.add('active');
                    }
                }
            }
        } else if (fase === 'semantico') {
            const rawOutput = (res && typeof res.output === 'string') ? res.output : (typeof res === 'string' ? res : '');
            if (res && (res.annotated_tree || res.tree)) {
                window.lastAnnotatedTree = res.annotated_tree || res.tree;
            }

            const lineas = rawOutput.split('\n').filter(l => l.trim());
            const errores = lineas.filter(l => l.startsWith('Error Semántico') || l.includes('Error'));
            const info = lineas.filter(l => !l.startsWith('Error Semántico') && !l.includes('Error'));

            function formatNodeLabel(name) {
                if (!name) return '';
                let escaped = name.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
                escaped = escaped.replace(/(\[ERROR:[^\]]+\])/g, '<span style="color:#ff6b6b; font-weight:bold; margin-left:4px;">$1</span>');
                escaped = escaped.replace(/(\[tipo:[^,\]]+(?:,\s*(?:valor|loc):[^\]]+)?\])/g, '<span style="color:#4ec9b0; font-weight:500; margin-left:8px; font-size:12px;">$1</span>');
                escaped = escaped.replace(/(Coerción implícita \([^)]+\)|Conversión explícita \([^)]+\))/g, '<span style="color:#dcdcaa; font-weight:600;">$1</span>');
                return escaped;
            }

            function renderTreeTextual(node, esRaiz = true) {
                if (!node) return '';
                const clickEvent = node.linea ? `onclick="irALinea(${node.linea}); event.stopPropagation();"` : "";
                const dataLineaAttr = node.linea ? `data-linea="${node.linea}"` : "";
                
                if (!node.children || node.children.length === 0) {
                    return `<li ${clickEvent}><span class="leaf-node" ${dataLineaAttr}>📄 ${formatNodeLabel(node.name)}</span></li>`;
                }
                
                const atributoAbierto = esRaiz ? 'open' : '';
                let html = `<li>
                    <details ${atributoAbierto}>
                        <summary class="parent-node" ${clickEvent} ${dataLineaAttr}><span class="tree-arrow">▶</span><span class="folder-icon">📁</span> ${formatNodeLabel(node.name)}</summary>
                        <ul>`;
                node.children.forEach(child => {
                    html += renderTreeTextual(child, false);
                });
                html += `</ul></details></li>`;
                return html;
            }

            const arbolAnotado = window.lastAnnotatedTree;

            let semTreeCont = document.getElementById('semantico_tree_container');
            if (!semTreeCont || !panelActivo.querySelector('#semantico_tree_container')) {
                let html = `
                    <div class="panel-header-sticky" style="display:flex; justify-content:space-between; align-items:center;">
                        <div style="font-size: 11px; color: var(--text-muted);"><span style="color:var(--accent-success); font-weight:600;">Árbol Sintáctico Anotado (AST Semántico)</span> (Carpetas anidadas - Clic para colapsar o ir a línea)</div>
                        <div style="display:flex; gap:5px;">
                            <button class="btn-reload" onclick="toggleExpandirArbol('semantico_tree_container', this)" data-expandido="false" title="Expandir o Colapsar Todo" style="padding: 3px 8px; display:flex; align-items:center; gap:3px;"><i data-lucide="chevrons-down" style="width:14px; height:14px;"></i> Expandir Todo</button>
                            <button class="btn-reload" onclick="exportarSemantico()" title="Exportar Árbol Anotado JSON" style="padding: 3px 8px; display:flex; align-items:center; gap:3px;"><i data-lucide="download" style="width:14px; height:14px;"></i> Exportar</button>
                        </div>
                    </div>
                    <div id="semantico_tree_container" style="width: 100%; height: calc(100% - 50px); overflow: auto; padding: 15px; font-family: var(--font-mono); font-size: 14px; display: block;"></div>
                `;
                if (panelActivo) panelActivo.innerHTML = html;
                semTreeCont = document.getElementById('semantico_tree_container');
            }

            if (semTreeCont) {
                if (arbolAnotado && arbolAnotado.children && arbolAnotado.children.length > 0) {
                    actualizarArbolConAnimacion(semTreeCont, '<ul class="ast-tree">' + renderTreeTextual(arbolAnotado, true) + '</ul>', arbolAnotado);
                } else if (errores.length > 0) {
                    semTreeCont.innerHTML = `
                        <div style="display: flex; flex-direction: column; align-items: center; justify-content: center; height: 100%; gap: 15px; color: var(--text-muted); text-align: center; padding: 20px;">
                            <i data-lucide="alert-triangle" style="width: 48px; height: 48px; color: #ff6b6b;"></i>
                            <div style="font-size: 16px; font-weight: bold; color: var(--text-primary);">Errores Semánticos Detectados</div>
                            <div style="text-align: left; width: 100%; max-width: 500px; margin-top: 10px;">
                                ${errores.map(l => {
                                    const m = l.match(/Línea\s+(\d+)/i);
                                    const ln = m ? m[1] : 1;
                                    return `<div class="interactive-log-line error-log" onclick="irALinea(${ln})" style="margin-bottom: 4px; padding: 6px 10px; border-radius: 4px; background: rgba(255,80,80,0.08); border-left: 3px solid #ff6b6b; cursor: pointer; font-family: var(--font-mono); font-size: 12px;">${l}</div>`;
                                }).join('')}
                            </div>
                        </div>
                    `;
                } else if (arbolAnotado) {
                    actualizarArbolConAnimacion(semTreeCont, '<ul class="ast-tree">' + renderTreeTextual(arbolAnotado, true) + '</ul>', arbolAnotado);
                } else {
                    semTreeCont.innerHTML = '<div class="success-log"><i data-lucide="check-circle" style="width:16px; height:16px; margin-right:5px;"></i> Análisis semántico completado sin árbol generado.</div>';
                }
            }

            const panelErrores = document.getElementById('panel_err_sem');
            if (panelErrores) {
                if (errores.length > 0) {
                    panelErrores.innerHTML = errores.map(l => {
                        const m = l.match(/Línea\s+(\d+)/i);
                        const ln = m ? m[1] : 1;
                        return `<div class="interactive-log-line error-log" onclick="irALinea(${ln})">${l}</div>`;
                    }).join('');
                } else {
                    panelErrores.innerHTML = '<div class="success-log"><i data-lucide="check-circle" style="width:16px; height:16px; margin-right:5px;"></i> Análisis semántico completado sin inconsistencias.</div>';
                }
            }
        } else if (fase === 'simbolos') {
            const data = res;
            let html = `
                <div class="panel-header-sticky" style="display: flex; justify-content: space-between; align-items: center;">
                    <div style="font-size: 11px; color: var(--text-muted);">Variables e identificadores detectados${esTiempoReal ? ' <span style="color: var(--accent-success); font-weight: 600;">● En vivo</span>' : ''}</div>
                    <div style="display: flex; gap: 5px;">
                        <button class="btn-reload" onclick="compilarFase('simbolos')" title="Refrescar" style="padding: 3px 8px;"><i data-lucide="refresh-cw" style="width:14px; height:14px;"></i></button>
                    </div>
                </div>
                <div class="table-container">
                    <table class="lexical-table">
                        <thead>
                            <tr><th>Identificador</th><th>Tipo / Contexto</th><th>Loc</th><th>Tamaño</th><th>Apariciones</th><th>Líneas de Aparición</th></tr>
                        </thead>
                        <tbody>
            `;
            if (!data.simbolos || data.simbolos.length === 0) {
                html += `<tr><td colspan="6" style="text-align: center; font-style: italic; color: var(--text-muted);">No se detectaron símbolos</td></tr>`;
            } else {
                data.simbolos.forEach(simbolo => {
                    const safeId = simbolo.identificador.replace(/</g, '&lt;').replace(/>/g, '&gt;');
                    const lineasArr = simbolo.lineas ? simbolo.lineas.split(',').map(l => l.trim()).filter(l => l) : [];
                    const totalApariciones = lineasArr.length;
                    const locVal = (simbolo.location !== null && simbolo.location !== undefined) ? simbolo.location : '-';
                    const tamVal = (simbolo.tamano_bytes !== null && simbolo.tamano_bytes !== undefined)
                        ? `${simbolo.tamano_bytes}B` + ((simbolo.offset_bytes !== null && simbolo.offset_bytes !== undefined) ? ` (+${simbolo.offset_bytes})` : '')
                        : '-';
                    // Líneas únicas para el resaltado del gutter
                    const lineasUnicas = [...new Set(lineasArr.map(l => parseInt(l, 10)))];
                    const lineasJSON = JSON.stringify(lineasUnicas);
                    // Crear links clickables para cada línea (conservando todos los números duplicados)
                    const lineasClickables = lineasArr.map(l =>
                        `<span class="badge-tipo badge-number" style="cursor:pointer; margin: 1px 2px; padding: 1px 6px; font-size: 11px;" onclick="irALinea(${parseInt(l, 10)}); event.stopPropagation();" title="Ir a línea ${l}">${l}</span>`
                    ).join(' ');
                    html += `
                        <tr class="rgb-table-row" onclick="irALinea(${parseInt(lineasArr[0] || '1', 10)})"
                            onmouseenter="resaltarLineasGutter(${lineasJSON.replace(/"/g, '&quot;')})"
                            onmouseleave="limpiarResaltadoGutter()">
                            <td><strong>${safeId}</strong></td>
                            <td><span class="badge-tipo badge-id">${simbolo.tipo}</span></td>
                            <td style="text-align: center; font-family: var(--font-mono);">${locVal}</td>
                            <td style="text-align: center; font-family: var(--font-mono); font-size: 11px;">${tamVal}</td>
                            <td style="text-align: center;"><span class="badge-tipo badge-keyword" style="font-size: 11px; padding: 1px 8px;">${totalApariciones}</span></td>
                            <td style="font-family: var(--font-mono);">${lineasClickables}</td>
                        </tr>
                    `;
                });
            }
            html += `</tbody></table></div>`;
            if (panelActivo) panelActivo.innerHTML = html;
        } else if (fase === 'intermedio') {
            const report = (typeof res === 'object' && res !== null && res.tac !== undefined) ? res : null;
            const tacStr = report ? report.tac : String(res || '');
            window.lastIntermedioRaw = tacStr;
            window.lastIntermedioReport = report;
            const lineas = tacStr.split('\n');
            let bloquesHTML = '';
            let bloqueActual = null;
            let totalInstrucciones = 0;
            const formatInstruction = (inst) => {
                const escaped = inst.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
                // Etiquetas tipo L1: o L_start:
                if (/^[A-Za-z_][A-Za-z0-9_]*:$/.test(inst.trim())) {
                    return `<span class="tac-label">${escaped}</span>`;
                }
                const tokenRegex = /("(?:\\.|[^"\\])*")|\b(if_false|if_true|if|goto|jmp|je|jne|jl|jg|jle|jge|call|ret|READ|WRITE|int_to_float|float_to_int|halt)\b|\b(t\d+)\b|\b(L\d+)\b|\b([0-9]+(?:\.[0-9]+)?)\b|([\$a-zA-Z_][a-zA-Z0-9_]*)|(&lt;=&gt;|&lt;=|&gt;=|&lt;&lt;|&gt;&gt;|&lt;|&gt;|&amp;&amp;|&amp;|[=!]=|[=+\-*\/^%!|]+)|(\S+)/g;
                return escaped.replace(tokenRegex, (match, str, kw, temp, label, num, id, op, other) => {
                    if (str) return `<span class="syntax-string">${str}</span>`;
                    if (kw) return `<span class="tac-keyword">${kw}</span>`;
                    if (temp) return `<span class="tac-temp">${temp}</span>`;
                    if (label) return `<span class="tac-label-ref">${label}</span>`;
                    if (num) return `<span class="tac-val">${num}</span>`;
                    if (id) return `<span class="tac-var">${id}</span>`;
                    if (op) return `<span class="tac-op">${op}</span>`;
                    return other || match;
                });
            };

            const renderTacBlock = (bloque) => {
                const header = bloque.numLinea
                    ? `<div class="tac-block-header" onclick="irALinea(${bloque.numLinea})" title="Clic para ir a la línea ${bloque.numLinea} en el editor">
                        <span class="tac-line-badge"><i data-lucide="corner-down-right" style="width:12px; height:12px;"></i> ${bloque.titulo || ('Línea ' + bloque.numLinea)}</span>
                        <span style="font-size:10px;"><i data-lucide="external-link" style="width:11px; height:11px; vertical-align:-1px;"></i> Ir al código</span>
                       </div>`
                    : `<div class="tac-block-header"><span>${bloque.titulo || 'Instrucciones'}</span></div>`;

                let rows = '';
                bloque.instrucciones.forEach((inst, idx) => {
                    const isLabel = /^[A-Za-z_][A-Za-z0-9_]*:$/.test(inst.trim());
                    const rowClass = isLabel ? 'tac-inst-row tac-label-row' : 'tac-inst-row';
                    rows += `
                        <div class="${rowClass}">
                            <span class="tac-inst-num">${isLabel ? '🏷️' : (idx + 1) + '.'}</span>
                            <span class="tac-inst-content">${formatInstruction(inst)}</span>
                        </div>
                    `;
                });

                return `
                    <div class="tac-block">
                        ${header}
                        <div class="tac-block-body">
                            ${rows}
                        </div>
                    </div>
                `;
            };

            lineas.forEach(linea => {
                const l = linea.trim();
                if (!l || l.startsWith('---') || l.startsWith('Generación finalizada')) return;

                // Soporte para comentarios de tipo "; Línea X", "; Estructura IF (Línea X)", "; Bucle WHILE (Línea X)"
                const matchComment = l.match(/^;\s*(?:(?:Traducción de la\s+)?Línea\s+(\d+)|(.+?\(Línea\s+(\d+)\)))/i);
                if (matchComment) {
                    if (bloqueActual && bloqueActual.instrucciones.length > 0) {
                        bloquesHTML += renderTacBlock(bloqueActual);
                    }
                    const numLn = matchComment[1] || matchComment[3] || null;
                    const desc = matchComment[2] ? matchComment[2] : (numLn ? `Línea ${numLn}` : 'Instrucciones');
                    bloqueActual = {
                        numLinea: numLn,
                        titulo: desc,
                        instrucciones: []
                    };
                } else if (l.startsWith(';')) {
                    // Otros comentarios
                    if (!bloqueActual) {
                        bloqueActual = { numLinea: null, titulo: l.replace(/^;\s*/, ''), instrucciones: [] };
                    }
                } else if (bloqueActual) {
                    bloqueActual.instrucciones.push(l);
                    totalInstrucciones++;
                } else {
                    if (!bloqueActual) {
                        bloqueActual = { numLinea: null, titulo: 'Inicialización', instrucciones: [] };
                    }
                    bloqueActual.instrucciones.push(l);
                    totalInstrucciones++;
                }
            });

            if (bloqueActual && bloqueActual.instrucciones.length > 0) {
                bloquesHTML += renderTacBlock(bloqueActual);
            }

            let subTabsHTML = '';
            let extraPanelsHTML = '';
            if (report) {
                const esc = (s) => String(s ?? '').replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
                const cuadRows = (report.cuadruplos || []).map(c =>
                    `<tr><td>${c.idx}</td><td><span class="badge-tipo badge-keyword">${esc(c.op)}</span></td><td>${esc(c.arg1)}</td><td>${esc(c.arg2)}</td><td><strong>${esc(c.res)}</strong></td></tr>`
                ).join('') || '<tr><td colspan="5">Sin cuádruplos</td></tr>';
                const triRows = (report.triplos || []).map(t =>
                    `<tr><td>(${t.idx})</td><td><span class="badge-tipo badge-keyword">${esc(t.op)}</span></td><td>${esc(t.arg1)}</td><td>${esc(t.arg2)}</td></tr>`
                ).join('') || '<tr><td colspan="4">Sin tríplos</td></tr>';
                const polacaHTML = (report.polaca || []).map((p, i) => `<div class="exec-line"><span class="exec-line-num">${i + 1}</span>${esc(p)}</div>`).join('') || '<div class="exec-line">Sin expresiones</div>';
                const pcodeHTML = (report.codigo_p || []).map((p, i) => `<div class="exec-line"><span class="exec-line-num">${i}</span>${esc(p)}</div>`).join('') || '<div class="exec-line">Sin código P</div>';
                const scHTML = (report.corto_circuito || []).map((p, i) => `<div class="exec-line"><span class="exec-line-num">${i + 1}</span>${esc(p)}</div>`).join('') || '<div class="exec-line">Sin sentencias de control con corto circuito</div>';
                const bpInsts = (report.backpatching && report.backpatching.instrucciones || []).map(p => `<div class="exec-line">${esc(p)}</div>`).join('') || '<div class="exec-line">Sin instrucciones</div>';
                const bpEvs = (report.backpatching && report.backpatching.eventos || []).map((e, i) => `<div class="exec-line"><span class="exec-line-num">${i + 1}</span>${esc(e)}</div>`).join('') || '<div class="exec-line">Sin parches aplicados</div>';

                subTabsHTML = `
                    <div class="subtab-bar">
                        <button class="subtab-btn active" onclick="cambiarSubTabIntermedio('tac', this)">3 Direcciones (TAC)</button>
                        <button class="subtab-btn" onclick="cambiarSubTabIntermedio('tuplas', this)">Cuádruplos / Tríplos</button>
                        <button class="subtab-btn" onclick="cambiarSubTabIntermedio('polaca', this)">Polaca</button>
                        <button class="subtab-btn" onclick="cambiarSubTabIntermedio('pcode', this)">Código P</button>
                        <button class="subtab-btn" onclick="cambiarSubTabIntermedio('cortocircuito', this)">Corto Circuito</button>
                        <button class="subtab-btn" onclick="cambiarSubTabIntermedio('backpatch', this)">Backpatching</button>
                    </div>
                `;
                extraPanelsHTML = `
                    <div id="inter_sub_tuplas" class="inter-sub oculto" style="padding:10px; overflow:auto;">
                        <h4 style="margin:6px 0;">Cuádruplos (op, arg1, arg2, resultado)</h4>
                        <table class="lexical-table"><thead><tr><th>#</th><th>Op</th><th>Arg1</th><th>Arg2</th><th>Res</th></tr></thead><tbody>${cuadRows}</tbody></table>
                        <h4 style="margin:14px 0 6px;">Tríplos (op, arg1, arg2)</h4>
                        <table class="lexical-table"><thead><tr><th>#</th><th>Op</th><th>Arg1</th><th>Arg2</th></tr></thead><tbody>${triRows}</tbody></table>
                    </div>
                    <div id="inter_sub_polaca" class="inter-sub oculto execution-output" style="padding:10px;">${polacaHTML}</div>
                    <div id="inter_sub_pcode" class="inter-sub oculto execution-output" style="padding:10px;">${pcodeHTML}</div>
                    <div id="inter_sub_cortocircuito" class="inter-sub oculto execution-output" style="padding:10px;">${scHTML}</div>
                    <div id="inter_sub_backpatch" class="inter-sub oculto" style="padding:10px; overflow:auto;">
                        <h4 style="margin:6px 0;">Código con Parches Aplicados</h4>
                        <div class="execution-output">${bpInsts}</div>
                        <h4 style="margin:12px 0 6px;">Bitácora de makelist / backpatch</h4>
                        <div class="execution-output">${bpEvs}</div>
                    </div>
                `;
            }

            let html = `
                <div class="tac-container">
                    <div class="panel-header-sticky" style="display: flex; justify-content: space-between; align-items: center;">
                        <div style="font-size: 11px; color: var(--text-muted);">Código Intermedio</div>
                        <div style="display: flex; gap: 5px;">
                            <button class="btn-reload" onclick="copiarCodigoIntermedio()" title="Copiar TAC al portapapeles" style="padding: 3px 8px; display:flex; align-items:center; gap:3px;"><i data-lucide="copy" style="width:14px; height:14px;"></i> Copiar</button>
                            <button class="btn-reload" onclick="compilarFase('intermedio')" title="Refrescar" style="padding: 3px 8px;"><i data-lucide="refresh-cw" style="width:14px; height:14px;"></i></button>
                        </div>
                    </div>
                    ${subTabsHTML}
                    <div id="inter_sub_tac" class="inter-sub tac-code-area">
                        ${bloquesHTML || '<div style="color:var(--text-muted); text-align:center; padding: 20px; font-style:italic;">No se generaron instrucciones intermedias.</div>'}
                        <div class="tac-summary-badge">
                            <i data-lucide="check-circle-2" style="width:15px; height:15px;"></i>
                            <span>Generación finalizada (${totalInstrucciones} instrucciones en 3 direcciones)</span>
                        </div>
                    </div>
                    ${extraPanelsHTML}
                </div>
            `;
            if (panelActivo) panelActivo.innerHTML = html;
        } else if (fase === 'optimizacion') {
            const opt = res && res.opt ? res.opt : null;
            const tm = res && res.tm ? res.tm : null;
            window.lastTmCodeRaw = tm ? tm.codigo_tm : '';
            const esc = (s) => String(s ?? '').replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
            let html = `
                <div class="panel-header-sticky" style="display:flex; justify-content:space-between; align-items:center;">
                    <div style="font-size:11px; color:var(--text-muted);">Optimización (Bloques Básicos / Mirilla) & Código Objeto TM</div>
                    <div style="display:flex; gap:5px;">
                        <button class="btn-reload" onclick="descargarTmCode()" style="padding:3px 8px; font-size:11px;">⬇ Descargar .tm</button>
                        <button class="btn-reload" onclick="compilarFase('optimizacion')" style="padding:3px 8px;"><i data-lucide="refresh-cw" style="width:14px; height:14px;"></i></button>
                    </div>
                </div>
                <div style="padding:10px; overflow:auto; height:calc(100% - 42px);">
            `;
            if (opt) {
                html += `<div style="margin-bottom:10px; font-size:12px;">Instrucciones TAC: <b>${opt.instrucciones_antes}</b> → <b>${opt.instrucciones_despues}</b></div>`;
                if (opt.mejoras && opt.mejoras.length > 0) {
                    html += `<h4 style="margin:6px 0;">Optimizaciones Aplicadas (Plegado, Fuerza, CSE, Mirilla, Código Muerto)</h4><div class="execution-output">${opt.mejoras.map(m => `<div class="exec-line">⚡ ${esc(m)}</div>`).join('')}</div>`;
                } else {
                    html += `<div style="color:var(--text-muted); font-size:12px; margin-bottom:8px;">No se encontraron redundancias adicionales para optimizar en este código.</div>`;
                }
                if (opt.ciclos && opt.ciclos.length > 0) {
                    html += `<h4 style="margin:10px 0 6px;">Ciclos Detectados en Grafo de Flujo (Unidad IV 4.2)</h4><div class="execution-output">${opt.ciclos.map(c => `<div class="exec-line">🔁 ${esc(c)}</div>`).join('')}</div>`;
                }
                html += `<h4 style="margin:10px 0 6px;">Bloques Básicos y Grafo de Flujo (CFG)</h4><div class="cfg-grid">`;
                (opt.bloques_basicos || []).forEach(b => {
                    const succ = (b.sucesores && b.sucesores.length) ? `→ ${b.sucesores.join(', ')}` : '→ FIN';
                    html += `<div class="tac-block"><div class="tac-block-header"><span><b>${esc(b.id)}</b></span><span class="cfg-edge-badge">${esc(succ)}</span></div><div class="tac-block-body">${b.instrucciones.map(i => `<div class="tac-inst-row"><span class="tac-inst-content">${esc(i)}</span></div>`).join('')}</div></div>`;
                });
                html += `</div>`;
                if (opt.tac_optimizado) {
                    html += `<h4 style="margin:12px 0 6px;">TAC Optimizado Reensamblado (Unidad IV 5.3)</h4><div class="execution-output">${esc(opt.tac_optimizado).split('\n').map((l, i) => `<div class="exec-line"><span class="exec-line-num">${i + 1}</span>${l}</div>`).join('')}</div>`;
                }
            }
            if (tm) {
                html += `<h4 style="margin:14px 0 6px;">Código Objeto Máquina TM (${tm.total_instrucciones} instrucciones)</h4><div class="execution-output">${esc(tm.codigo_tm).split('\n').map(l => `<div class="exec-line">${l}</div>`).join('')}</div>`;
            }
            html += `</div>`;
            if (panelActivo) panelActivo.innerHTML = html;
        } else if (fase === 'paradigmas') {
            if (panelActivo) {
                panelActivo.innerHTML = `
                    <div class="panel-header-sticky"><div style="font-size:11px; color:var(--text-muted);">Unidad V: Lenguajes de Programación & Plan de Estudios (Unidades I–V)</div></div>
                    <div style="padding:12px; overflow:auto; height:calc(100% - 42px); font-size:13px; line-height:1.5;">
                        <h4 style="margin:0 0 8px;">Lenguajes, Paradigmas y Máquinas Virtuales</h4>
                        <table class="lexical-table" style="margin-bottom:14px;">
                            <thead><tr><th>Paradigma</th><th>Ejemplo en este IDE</th><th>Estrategia de Compilación / Ejecución</th></tr></thead>
                            <tbody>
                                <tr><td><strong>Orientado a Objetos Puro / Dinámico</strong></td><td><b>Ruby</b> (<code>.rb</code>)</td><td>En producción: Lexer/Ripper → AST/Prism → Bytecode YARV + YJIT. En este IDE: sigils (<code>@</code>,<code>@@</code>,<code>$</code>), tipado fuerte, <code>&lt;=&gt;</code>, bloques → TAC / TM.</td></tr>
                                <tr><td><strong>Estructurado / Imperativo</strong></td><td><b>Indómito / C / TINY</b> (<code>.indomito</code>, <code>.c</code>, <code>.tny</code>)</td><td>AST → TAC → Código Objeto <code>.tm</code> → Máquina Virtual TM / TM-FP (registros R0..R7).</td></tr>
                                <tr><td><strong>Multiparadigma / Dinámico</strong></td><td><b>Python</b> (<code>.py</code>)</td><td>Indentación (INDENT/DEDENT), inferencia dinámica de tipos → TAC / VM.</td></tr>
                                <tr><td><strong>Declarativo / Marcado</strong></td><td><b>HTML</b> (<code>.html</code>)</td><td>Análisis léxico de etiquetas → Árbol DOM → Renderizado en motor del navegador.</td></tr>
                                <tr><td><strong>Orientado a Objetos Clásico</strong></td><td>Java / C++ / C#</td><td>Tablas de métodos virtuales (vtable), herencia, objetos en Heap + GC.</td></tr>
                                <tr><td><strong>Funcional</strong></td><td>Haskell / Lisp / Erlang</td><td>Funciones puras, inmutabilidad, recursión de cola y evaluación perezosa.</td></tr>
                                <tr><td><strong>Máquinas Virtuales</strong></td><td>YARV / TM / Código P / JVM</td><td>Independencia de arquitectura mediante bytecode o código intermedio portable.</td></tr>
                            </tbody>
                        </table>
                        <h4 style="margin:6px 0 8px;">Cobertura del Plan de Estudios — Compiladores II (Unidades I–V)</h4>
                        <table class="lexical-table">
                            <thead><tr><th>Unidad</th><th>Tema del Programa</th><th>Implementación Verificable en el IDE</th></tr></thead>
                            <tbody>
                                <tr><td><b>Unidad I</b></td><td>Análisis Semántico</td><td>AST anotado con atributos sintetizados (<code>[tipo, valor]</code>), chequeo/conversión de tipos, tipado fuerte Ruby, ámbito y Tabla de Símbolos con <code>loc</code>.</td></tr>
                                <tr><td><b>Unidad II</b></td><td>Código Intermedio</td><td>TAC (3 direcciones), Cuádruplos, Tríplos, Notación Polaca, Código P, Corto Circuito y <em>Backpatching</em> (<code>makelist</code>/<code>backpatch</code>).</td></tr>
                                <tr><td><b>Unidad III</b></td><td>Ambientes de Ejecución</td><td>Memoria estática (<code>dMem</code>), Pila de Registros de Activación (<code>factorial(4)</code>), Montículo (Heap) y Recolección de Basura <em>Mark &amp; Sweep</em>.</td></tr>
                                <tr><td><b>Unidad IV</b></td><td>Generación y Optimización</td><td>Bloques Básicos, CFG, Detección de Ciclos, Plegado de constantes, CSE, Fuerza, Mirilla, Código Muerto, Reensamblado y Código Objeto <code>.tm</code>.</td></tr>
                                <tr><td><b>Unidad V</b></td><td>Lenguajes de Programación</td><td>Compilación multiparadigma real en WebAssembly (C, TINY, Python, Ruby, HTML) y ejecución en Máquina Virtual TM.</td></tr>
                            </tbody>
                        </table>
                    </div>
                `;
            }
        } else if (fase === 'ejecucion' && panelActivo) {
            if (res && res.mode === 'html') {
                panelActivo.innerHTML = `
                    <div class="panel-header-sticky" style="display:flex; justify-content:space-between; align-items:center;">
                        <div style="font-size:11px; color:var(--text-muted);">Vista Previa HTML en Vivo</div>
                        <button class="btn-reload" onclick="compilarFase('ejecucion')" style="padding:3px 8px;"><i data-lucide="refresh-cw" style="width:14px; height:14px;"></i></button>
                    </div>
                    <iframe id="html_preview_frame" sandbox="allow-scripts" style="width:100%; height:calc(100% - 42px); border:none; background:#fff;"></iframe>
                `;
                const frame = document.getElementById('html_preview_frame');
                if (frame) frame.srcdoc = res.html;
            } else if (res && res.mode === 'tm') {
                window.lastTmRun = res;
                renderizarPanelEjecucionTM(panelActivo, res);
            } else {
                const txt = typeof res === 'string' ? res : JSON.stringify(res, null, 2);
                panelActivo.innerHTML = `<div class="execution-output">${txt}</div>`;
            }
        } else if (panelActivo) {
            const lineas = res.split('\n');
            let html = `
                <div class="panel-header-sticky">
                    <div style="font-size: 11px; color: var(--text-muted);">${lineas.length} línea(s) de salida</div>
                    <button class="btn-reload" onclick="compilarFase('${fase}')" title="Refrescar" style="padding: 3px 8px;"><i data-lucide="refresh-cw" style="width:14px; height:14px;"></i></button>
                </div>
                <div class="execution-output">
            `;
            lineas.forEach((l, i) => {
                const safe = l.replace(/</g, '&lt;').replace(/>/g, '&gt;');
                if (l.includes('Error') || l.includes('error')) {
                    html += `<div class="exec-line exec-error"><span class="exec-line-num">${i + 1}</span>${safe}</div>`;
                } else if (l.trim() === '') {
                    html += `<div class="exec-line"><span class="exec-line-num">${i + 1}</span>&nbsp;</div>`;
                } else {
                    html += `<div class="exec-line"><span class="exec-line-num">${i + 1}</span>${safe}</div>`;
                }
            });
            html += '</div>';
            panelActivo.innerHTML = html;
        }

        setTimeout(() => { if (window.lucide) lucide.createIcons(); }, 10);
    } catch (e) {
        console.error("Error en compilación:", e);
        if (panelActivo) panelActivo.innerHTML = `<div class="panel-header-sticky"><div style="font-size: 11px; color: #ff6b6b;">Error en compilación</div></div><div class="interactive-log-line error-log" style="margin-top:8px;">${e.message}</div>`;
    }
}

function showRightPanel(e, id) {
    document.querySelectorAll('.right-content').forEach(el => el.classList.add('oculto'));
    document.querySelectorAll('.right-panels .tab').forEach(el => el.classList.remove('active'));
    const panel = document.getElementById('panel_' + id);
    if (panel) panel.classList.remove('oculto');
    e.target.classList.add('active');
    compilarFase(id);
}

function toggleAmpliarSintactico(btn) {
    const panels = document.getElementById('right_panels');
    if (!panels) return;

    if (panels.dataset.ampliado === "true") {
        panels.style.position = '';
        panels.style.top = '';
        panels.style.right = '';
        panels.style.bottom = '';
        panels.style.left = '';
        panels.style.width = panels.dataset.prevWidth || '300px';
        panels.style.zIndex = '';
        panels.dataset.ampliado = "false";
        btn.innerHTML = '<i data-lucide="maximize" style="width:14px; height:14px;"></i> Ampliar';
        setTimeout(() => { if (window.lucide) lucide.createIcons(); }, 10);
        const mainLayout = document.querySelector('.main-layout');
        if (mainLayout) mainLayout.style.overflow = '';
    } else {
        panels.dataset.prevWidth = panels.style.width || window.getComputedStyle(panels).width;
        panels.style.position = 'fixed';
        panels.style.top = '0';
        panels.style.right = '0';
        panels.style.bottom = '0';
        panels.style.left = '0';
        panels.style.width = '100vw';
        panels.style.height = '100vh';
        panels.style.zIndex = '9999';
        panels.dataset.ampliado = "true";
        btn.innerHTML = '<i data-lucide="minimize" style="width:14px; height:14px;"></i> Restaurar';
        setTimeout(() => { if (window.lucide) lucide.createIcons(); }, 10);
        const mainLayout = document.querySelector('.main-layout');
        if (mainLayout) mainLayout.style.overflow = 'hidden';
    }
}

window.lastAnnotatedTree = null;

function exportarSintactico() {
    const arbolExportar = window.lastSintacticoData && window.lastSintacticoData.tree;
    if (!arbolExportar) {
        if (typeof mostrarNotificacion === 'function') {
            mostrarNotificacion("No hay árbol sintáctico para exportar", true);
        }
        return;
    }
    const dataStr = JSON.stringify(arbolExportar, null, 2);
    const blob = new Blob([dataStr], { type: "application/json" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = "arbol_sintactico.json";
    document.body.appendChild(a);
    a.click();
    document.body.removeChild(a);
    URL.revokeObjectURL(url);
    if (typeof mostrarNotificacion === 'function') {
        mostrarNotificacion('<i data-lucide="download" style="width:14px; height:14px; display:inline-block; vertical-align:-2px; margin-right:4px;"></i> Árbol sintáctico exportado');
    }
}

function exportarSemantico() {
    const arbolExportar = window.lastAnnotatedTree;
    if (!arbolExportar) {
        if (typeof mostrarNotificacion === 'function') {
            mostrarNotificacion("No hay árbol anotado para exportar", true);
        }
        return;
    }
    const dataStr = JSON.stringify(arbolExportar, null, 2);
    const blob = new Blob([dataStr], { type: "application/json" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = "arbol_anotado_semantico.json";
    document.body.appendChild(a);
    a.click();
    document.body.removeChild(a);
    URL.revokeObjectURL(url);
    if (typeof mostrarNotificacion === 'function') {
        mostrarNotificacion('<i data-lucide="download" style="width:14px; height:14px; display:inline-block; vertical-align:-2px; margin-right:4px;"></i> Árbol semántico exportado');
    }
}

function copiarCodigoIntermedio() {
    if (!window.lastIntermedioRaw) {
        if (typeof mostrarNotificacion === 'function') {
            mostrarNotificacion("No hay código intermedio generado para copiar", true);
        }
        return;
    }
    navigator.clipboard.writeText(window.lastIntermedioRaw).then(() => {
        if (typeof mostrarNotificacion === 'function') {
            mostrarNotificacion('<i data-lucide="check" style="width:14px; height:14px; display:inline-block; vertical-align:-2px; margin-right:4px;"></i> Código 3AC copiado al portapapeles');
        }
    }).catch(() => {
        if (typeof mostrarNotificacion === 'function') {
            mostrarNotificacion("Error al copiar al portapapeles", true);
        }
    });
}

function showBottomPanel(e, id) {
    document.querySelectorAll('.bottom-content').forEach(el => el.classList.add('oculto'));
    document.querySelectorAll('.bottom-panels .tab').forEach(el => el.classList.remove('active'));
    const panel = document.getElementById('panel_' + id);
    if (panel) panel.classList.remove('oculto');
    e.target.classList.add('active');

    if (id === 'err_lex') compilarFase('lexico');
    else if (id === 'err_sin') compilarFase('sintactico');
    else if (id === 'err_sem') compilarFase('semantico');
}

function cambiarSubTabIntermedio(tab, btn) {
    document.querySelectorAll('#panel_intermedio .inter-sub').forEach(el => el.classList.add('oculto'));
    const target = document.getElementById('inter_sub_' + tab);
    if (target) target.classList.remove('oculto');
    if (btn && btn.parentElement) {
        btn.parentElement.querySelectorAll('.subtab-btn').forEach(b => b.classList.remove('active'));
        btn.classList.add('active');
    }
}

const DEFAULT_TM_INPUTS = {
    'ejercicio1.indomito': '5',
    'ejercicio2.indomito': '8.5',
    'ejercicio3.indomito': '1, 18, 5',
    'ejercicio4.indomito': '4',
    'ejercicio5.indomito': '2, 101, 1000000, 1000000, 1000000, 1000000, 1000000, 1000000, 3500000, 1000000, 1000000, 1000000, 1000000, 1000000, 202, 2000000, 2000000, 2000000, 2000000, 2000000, 2000000, 2500000, 2000000, 2000000, 2000000, 2000000, 2000000'
};
let lastInputPresetFile = null;
window.currentDefaultTmInputs = '5';

function syncDefaultInputsForFile(filename) {
    const base = String(filename || '').split('/').pop().toLowerCase();
    if (!base || base === lastInputPresetFile) return;
    lastInputPresetFile = base;
    const preset = Object.prototype.hasOwnProperty.call(DEFAULT_TM_INPUTS, base)
        ? DEFAULT_TM_INPUTS[base]
        : '5';
    window.currentDefaultTmInputs = preset;
    const el = document.getElementById('tm_inputs_field');
    if (el) {
        el.value = preset;
    }
}

function leerEntradasTM() {
    const el = document.getElementById('tm_inputs_field');
    const raw = el ? el.value : (window.currentDefaultTmInputs || '5');
    if (!String(raw).trim()) return [];
    return String(raw).split(/[,\s]+/).map(x => parseFloat(x)).filter(n => !Number.isNaN(n));
}

function descargarTmCode() {
    if (!window.lastTmCodeRaw) return;
    const blob = new Blob([window.lastTmCodeRaw], { type: 'text/plain' });
    const a = document.createElement('a');
    a.href = URL.createObjectURL(blob);
    a.download = 'programa.tm';
    a.click();
}

function renderizarPanelEjecucionTM(panelActivo, res) {
    const st = res.state;
    const esc = (s) => String(s ?? '').replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
    const prevInputVal = document.getElementById('tm_inputs_field')
        ? document.getElementById('tm_inputs_field').value
        : (window.currentDefaultTmInputs || '5');
    let regsHTML = '';
    let memHTML = '';
    if (st) {
        const regNames = ['AC (R0)', 'AC1 (R1)', 'R2', 'R3', 'R4', 'GP (R5)', 'MP (R6)', 'PC (R7)'];
        const fmtReg = (v) => (typeof v === 'number' && !Number.isInteger(v) && typeof TinyMachineVM !== 'undefined')
            ? TinyMachineVM.formatFloat(v)
            : v;
        regsHTML = `<div class="tm-regs-grid">` +
            st.reg.map((v, i) => `<div class="tm-reg-card ${i === 7 ? 'pc-reg' : ''}"><span class="tm-reg-name">${regNames[i]}</span><span class="tm-reg-val">${fmtReg(v)}</span></div>`).join('') +
            `</div>`;
        const vars = st.mapaMemoria || [];
        memHTML = `<table class="lexical-table"><thead><tr><th>Loc (dMem)</th><th>Variable</th><th>Tipo</th><th>Valor</th></tr></thead><tbody>` +
            (vars.length > 0
                ? vars.map(m => {
                    const rawVal = st.dMem[m.location];
                    const tipoVar = m.tipo || 'int';
                    const esTipoReal = /^(float|double|real|decimal)$/i.test(tipoVar);
                    const dispVal = (esTipoReal && typeof TinyMachineVM !== 'undefined')
                        ? TinyMachineVM.formatFloat(rawVal)
                        : rawVal;
                    return `<tr><td>${m.location}</td><td><strong>${esc(m.variable)}</strong></td><td><span class="badge-tipo badge-id">${esc(tipoVar)}</span></td><td style="font-family:var(--font-mono);">${esc(dispVal)}</td></tr>`;
                }).join('')
                : `<tr><td colspan="4" style="text-align:center; color:var(--text-muted);">Sin variables estáticas</td></tr>`) +
            `</tbody></table>`;
    }

    const heapHTML = (typeof RuntimeEnvSimulator !== 'undefined')
        ? `<div class="heap-blocks-grid">` + RuntimeEnvSimulator.heapBlocks.map(b => `<span class="heap-block-card ${b.reachable ? '' : 'garbage'}">${esc(b.id)}: ${esc(b.label)} (${b.size}B)</span>`).join('') + `</div>`
        : '';

    const langBadge = typeof LanguageMode !== 'undefined'
        ? (typeof LanguageMode.getDisplayName === 'function' ? LanguageMode.getDisplayName() : LanguageMode.getMode().toUpperCase())
        : 'INDÓMITO / C';
    const summaryHTML = st ? `
        <div class="review-summary-bar">
            <span class="review-pill">Modo: ${esc(langBadge)}</span>
            <span class="review-pill ${st.error ? 'err' : 'ok'}">${st.error ? '✕ Error en VM' : '✓ Ejecución Correcta'}</span>
            <span class="review-pill">Ciclos: ${st.steps}</span>
            <span class="review-pill">Salidas: [${esc(st.outputs.join(', '))}]</span>
        </div>
    ` : '';

    panelActivo.innerHTML = `
        <div class="panel-header-sticky" style="display:flex; justify-content:space-between; align-items:center;">
            <div style="font-size:11px; color:var(--text-muted);">Máquina Virtual TM & Ambiente de Ejecución</div>
            <div style="display:flex; gap:5px;">
                <button class="btn-reload" onclick="iniciarPasoAPasoTM()" style="padding:3px 8px; font-size:11px;">⏭ Iniciar Paso</button>
                <button class="btn-reload" onclick="avanzarPasoTM()" style="padding:3px 8px; font-size:11px;">▶ Paso</button>
                <button class="btn-reload" onclick="compilarFase('ejecucion')" style="padding:3px 8px; font-size:11px;">▶ Ejecutar Todo</button>
            </div>
        </div>
        <div style="padding:10px; overflow:auto; height:calc(100% - 42px);">
            ${summaryHTML}
            <div class="tm-input-bar">
                <label for="tm_inputs_field"><strong>Entradas (IN / read / scanf / input):</strong></label>
                <input id="tm_inputs_field" type="text" value="${esc(prevInputVal)}" placeholder="Ej: 5 o 1, 18, 5 o 8.5" onkeydown="if(event.key==='Enter') compilarFase('ejecucion')">
            </div>
            <div class="execution-output" style="margin-bottom:10px;">${esc(res.output).split('\n').map((l, i) => `<div class="exec-line"><span class="exec-line-num">${i + 1}</span>${l}</div>`).join('')}</div>
            <h4 style="margin:6px 0;">Registros TM (R0..R7)</h4>
            ${regsHTML}
            <h4 style="margin:8px 0 4px;">Memoria Estática (dMem)</h4>
            ${memHTML}
            <div style="border-top:1px solid var(--border-color); padding-top:10px; margin-top:12px;">
                <h4 style="margin:4px 0;">Pila de Activación & Montículo (Unidad III)</h4>
                <div style="display:flex; gap:6px; margin-bottom:8px; flex-wrap:wrap;">
                    <button class="subtab-btn" onclick="simularPilaUnidad3()">Simular Pila factorial(4)</button>
                    <button class="subtab-btn" onclick="agregarObjetoHeapUnidad3(true)">+ Objeto Vivo</button>
                    <button class="subtab-btn" onclick="agregarObjetoHeapUnidad3(false)">+ Objeto Huérfano</button>
                    <button class="subtab-btn" onclick="ejecutarGCUnidad3()">Ejecutar GC (Mark & Sweep)</button>
                    <button class="subtab-btn" onclick="reiniciarHeapUnidad3()">Reiniciar Heap</button>
                </div>
                <div id="unidad3_heap_view">${heapHTML}</div>
                <div id="unidad3_sim_log"></div>
            </div>
        </div>
    `;
}

async function iniciarPasoAPasoTM() {
    if (typeof CompilerEngine !== 'undefined' && typeof CompilerEngine.ensureWasm === 'function') {
        await CompilerEngine.ensureWasm();
    }
    const editorEl = document.getElementById('editor');
    const code = editorEl ? editorEl.value : '';
    const tm = CompilerEngine.generarTM(code);
    if (!tm || !tm.success) {
        if (typeof mostrarNotificacion === 'function') {
            mostrarNotificacion((tm && tm.codigo_tm) || 'No se pudo generar código TM para este archivo.', true);
        }
        return;
    }
    TinyMachineVM.init(tm.codigo_tm, tm.mapa_memoria || [], leerEntradasTM());
    const panel = document.getElementById('panel_ejecucion');
    if (panel) {
        renderizarPanelEjecucionTM(panel, { mode: 'tm', output: `Modo paso a paso iniciado. PC=${TinyMachineVM.state.reg[7]}`, state: TinyMachineVM.state });
    }
}

async function avanzarPasoTM() {
    if (!TinyMachineVM.state) {
        await iniciarPasoAPasoTM();
        return;
    }
    const st = TinyMachineVM.step();
    const pc = st.reg[7];
    const nextInst = st.iMem[pc] ? st.iMem[pc].raw : 'FIN';
    const out = `Ciclo #${st.steps} | Siguiente PC=${pc}: ${nextInst}\nSalidas: [${st.outputs.join(', ')}]${st.error ? '\n' + st.error : ''}`;
    const panel = document.getElementById('panel_ejecucion');
    if (panel) {
        renderizarPanelEjecucionTM(panel, { mode: 'tm', output: out, state: st });
    }
}

function simularPilaUnidad3() {
    if (typeof RuntimeEnvSimulator === 'undefined') return;
    const steps = RuntimeEnvSimulator.simularRecursionFactorial(4);
    const el = document.getElementById('unidad3_sim_log');
    if (!el) return;
    const framesHTML = steps.map((s, i) => `
        <div class="stack-frame-card">
            <div><strong>Paso ${i + 1}:</strong> ${s.accion}</div>
            <div class="stack-frame-meta">Pila: ${s.frames.map(f => `[${f.nombre} | ctrl:${f.enlaceControl} | acc:${f.enlaceAcceso} | ret:${f.dirRetorno} | ${f.local}]`).join(' ▸ ')}</div>
        </div>
    `).join('');
    el.innerHTML = `<div class="stack-frames-list">${framesHTML}</div>`;
}

function renderizarHeapUnidad3() {
    if (typeof RuntimeEnvSimulator === 'undefined') return;
    const hv = document.getElementById('unidad3_heap_view');
    if (hv) {
        hv.innerHTML = `<div class="heap-blocks-grid">` + RuntimeEnvSimulator.heapBlocks.map(b => `<span class="heap-block-card ${b.reachable ? '' : 'garbage'}">${b.id}: ${b.label} (${b.size}B)</span>`).join('') + `</div>`;
    }
}

function agregarObjetoHeapUnidad3(reachable) {
    if (typeof RuntimeEnvSimulator === 'undefined') return;
    const label = reachable ? `ObjVivo_${RuntimeEnvSimulator.nextObjId}` : `Basura_${RuntimeEnvSimulator.nextObjId}`;
    RuntimeEnvSimulator.asignarObjeto(label, reachable ? 48 : 32, reachable);
    renderizarHeapUnidad3();
}

function reiniciarHeapUnidad3() {
    if (typeof RuntimeEnvSimulator === 'undefined') return;
    RuntimeEnvSimulator.resetHeap();
    renderizarHeapUnidad3();
    const el = document.getElementById('unidad3_sim_log');
    if (el) el.innerHTML = '';
}

function ejecutarGCUnidad3() {
    if (typeof RuntimeEnvSimulator === 'undefined') return;
    const { blocks, log } = RuntimeEnvSimulator.ejecutarMarkAndSweep();
    const hv = document.getElementById('unidad3_heap_view');
    if (hv) {
        hv.innerHTML = `<div class="heap-blocks-grid">` + blocks.map(b => `<span class="heap-block-card ${b.reachable ? '' : 'garbage'}">${b.id}: ${b.label} (${b.size}B)</span>`).join('') + `</div>`;
    }
    const el = document.getElementById('unidad3_sim_log');
    if (el) {
        el.innerHTML = `<div class="execution-output">` + log.map((l, i) => `<div class="exec-line"><span class="exec-line-num">${i + 1}</span>${l}</div>`).join('') + `</div>`;
    }
}

async function revisarTodoParaMaestra() {
    const fases = ['lexico', 'sintactico', 'semantico', 'simbolos', 'intermedio', 'optimizacion'];
    const editorEl = document.getElementById('editor');
    const codigo = editorEl ? editorEl.value : '';
    const lang = typeof LanguageMode !== 'undefined' ? LanguageMode.getMode() : 'c';

    document.querySelectorAll('.right-panels .tab').forEach(t => {
        t.classList.remove('tab-status-ok', 'tab-status-err');
    });

    for (const fase of fases) {
        const res = await CompilerEngine.compilar(fase, codigo);
        const tab = document.querySelector(`.right-panels .tab[onclick*="${fase}"]`);
        if (!tab) continue;
        let ok = true;
        if (fase === 'lexico' || fase === 'sintactico' || fase === 'semantico') {
            ok = Boolean(res && res.success && (!res.errores || res.errores.length === 0));
        } else if (fase === 'intermedio') {
            ok = Boolean(res && (res.success === undefined || res.success));
        } else if (fase === 'optimizacion') {
            ok = lang === 'html' ? true : Boolean(res && res.opt && res.opt.success);
        }
        tab.classList.add(ok ? 'tab-status-ok' : 'tab-status-err');
    }
    await compilarFase('lexico', true);
    await compilarFase('sintactico', true);
    await compilarFase('semantico', true);
    window.lastTmRun = null;
    await compilarFase('ejecucion');
    const execTab = document.querySelector('.right-panels .tab[onclick*="ejecucion"]');
    if (execTab) {
        const execOk = lang === 'html' ? true : Boolean(window.lastTmRun && window.lastTmRun.success);
        execTab.classList.add(execOk ? 'tab-status-ok' : 'tab-status-err');
    }
}

function cambiarModoLenguaje(modo) {
    if (typeof LanguageMode !== 'undefined') LanguageMode.setMode(modo, true);
    resetearUltimoCodigoCompilado();
    if (typeof handleInput === 'function') handleInput(false);
    const tabActiva = document.querySelector('.right-panels .tab.active');
    if (tabActiva) {
        const m = (tabActiva.getAttribute('onclick') || '').match(/showRightPanel\(event,\s*['"]([^'"]+)['"]\)/);
        if (m && m[1]) compilarFase(m[1]);
    }
}

function cargarEjemploRapido(nombre) {
    if (!nombre) return;
    const vfsDefaults = (typeof VirtualFS !== 'undefined' && VirtualFS.defaultFiles) ? VirtualFS.defaultFiles : {};
    const ejemplos = {
        'ejercicio1.indomito': vfsDefaults['/ejercicio1.indomito'] || `// Grupo 6 - Ejercicio 1 (Secuencial)\n// Calcula e imprime el numero de segundos que hay en un determinado numero de dias.\n// Entradas: dias (entero) -> Ejemplo: 5  => Salida: 432000\nmain {\n    int dias, segundos;\n    scanf("%d", &dias);\n    segundos = dias * 86400;\n    printf("%d", segundos);\n}\n`,
        'ejercicio2.indomito': vfsDefaults['/ejercicio2.indomito'] || `// Grupo 6 - Ejercicio 2 (Selectivo)\n// Dada la calificacion de un alumno en un examen, escribe "aprobado=1"\n// si su calificacion es mayor o igual que 8 y "reprobado=0" en caso contrario.\n// Entradas: calif (real) -> Ejemplos: 8.5 => aprobado=1 | 7.5 => reprobado=0\nmain {\n    float calif;\n    scanf("%f", &calif);\n    if (calif >= 8.0) {\n        printf("aprobado=1");\n    } else {\n        printf("reprobado=0");\n    }\n}\n`,
        'ejercicio3.indomito': vfsDefaults['/ejercicio3.indomito'] || `// Grupo 6 - Ejercicio 3 (Selectivo - Hospital, Tabla 2.21)\n// Costos diarios por tipo de enfermedad: 1=25, 2=16, 3=20, 4=32.\n// Pacientes con edad entre 14 y 22 anos implican un costo adicional del 10%.\n// Entradas: tipo, edad, dias -> Ejemplo: 1, 18, 5 => Salida: 137.5\nmain {\n    int tipo, edad, dias;\n    float costo = 0.0;\n    scanf("%d %d %d", &tipo, &edad, &dias);\n    switch (tipo) {\n        case 1:\n            costo = dias * 25.0;\n            break;\n        case 2:\n            costo = dias * 16.0;\n            break;\n        case 3:\n            costo = dias * 20.0;\n            break;\n        case 4:\n            costo = dias * 32.0;\n            break;\n        default:\n            costo = 0.0;\n            break;\n    }\n    if (edad >= 14 && edad <= 22) {\n        costo = costo * 1.10;\n    }\n    printf("%f", costo);\n}\n`,
        'ejercicio4.indomito': vfsDefaults['/ejercicio4.indomito'] || `// Grupo 6 - Ejercicio 4 (Repetitivo)\n// Lee un numero entero N y calcula la serie: 1 - 1/2 + 1/3 - 1/4 + ... +/- 1/N\n// Entradas: n (entero) -> Ejemplo: 4 => Salida: 0.583333333333\nmain {\n    int n, i;\n    float suma = 0.0;\n    float termino;\n    scanf("%d", &n);\n    for (i = 1; i <= n; i++) {\n        termino = 1.0 / i;\n        if (i % 2 == 0) {\n            suma -= termino;\n        } else {\n            suma += termino;\n        }\n    }\n    printf("%f", suma);\n}\n`,
        'ejercicio5.indomito': vfsDefaults['/ejercicio5.indomito'] || `// Grupo 6 - Ejercicio 5 (Repetitivo - Secretaria de Industrias)\n// Entradas: N, y por cada fabrica i: clave (entero) y 12 meses (reales).\n// Calcula e imprime:\n//   d) Totales anuales de produccion de cada fabrica\n//   e) Clave y total de la fabrica que mas produjo en el ano\n//   f) Claves de fabricas cuya produccion en julio (mes 7) supero 3000000\nmain {\n    int n, i, j, clave, mejor_clave;\n    float mes, total_anual, max_prod;\n    scanf("%d", &n);\n    max_prod = 0.0;\n    mejor_clave = 0;\n    i = 1;\n    while (i <= n) {\n        scanf("%d", &clave);\n        total_anual = 0.0;\n        j = 1;\n        while (j <= 12) {\n            scanf("%f", &mes);\n            total_anual = total_anual + mes;\n            if (j == 7 && mes > 3000000.0) {\n                printf("Fabrica con julio superior a 3000000:");\n                printf("%d", clave);\n            }\n            j++;\n        }\n        printf("Total anual de fabrica:");\n        printf("%d", clave);\n        printf("%f", total_anual);\n        if (i == 1 || total_anual > max_prod) {\n            max_prod = total_anual;\n            mejor_clave = clave;\n        }\n        i++;\n    }\n    if (n > 0) {\n        printf("Fabrica con mayor produccion anual:");\n        printf("%d", mejor_clave);\n        printf("%f", max_prod);\n    }\n}\n`,
        'factorial.rb': `# Factorial en Ruby (Unidades I-V)\nx = gets.to_i\nfact = 1\nwhile x > 0\n  fact = fact * x\n  x -= 1\nend\nputs fact\n`,
        'sintaxis_y_bloques.rb': `# Sintaxis Ruby: sigils, <=>, unless, rangos y bloques\nPI = 3\n@nivel = 5 <=> 8\n@@estado = 8 <=> 8\n$mayor = 9 <=> 2\nputs @nivel\nputs @@estado\nputs $mayor\nunless @nivel > 0\n  (1..4).each { |n| puts n * n }\nend\n`,
        'error_tipado_fuerte.rb': `# Prueba de Tipado Fuerte y NameError en Ruby\nnombre = "Ruby"\nnumero = 5\nmezcla = nombre + numero\nputs no_definida\n`,
        'factorial.tny': `{ Sample program in TINY language - computes factorial }\nread x;\nif 0 < x then\n  fact := 1;\n  repeat\n    fact := fact * x;\n    x := x - 1\n  until x = 0;\n  write fact\nend`,
        'compiladores2.tny': `{ Programa didactico de Compiladores II }\nread expo;\nread examen;\ncalif := (expo * 3) + (examen * 7);\nif 69 < calif then\n  felicidad := 1;\n  dias := 0;\n  repeat\n    felicidad := felicidad * 2;\n    dias := dias + 1\n  until dias = 3;\n  write felicidad\nelse\n  repasos := 10 - expo;\n  write repasos\nend`,
        'rubrica_valido.tny': `{ PROGRAMA VALIDO QUE DEMUESTRA TODAS LAS REGLAS DE LA RUBRICA }\nread total;\npasos := 0;\nif 0 < total then\n  total := total + total;\n  repeat\n    pasos := pasos + 1\n  until pasos = 3\nend;\nwrite total`,
        'rubrica_errores.tny': `{ PRUEBA DE LOS 5 ERRORES SEMANTICOS DE LA RUBRICA }\nread x;\nx := 1 < 2;\nif 100 then\n  x := 1\nend;\nwrite 5 = 5;\nx := 10 + (1 < 2);\nrepeat\n  x := x + 1\nuntil 0`,
        'ejemplo.c': `#include <stdio.h>\nint main() {\n    int x, fact;\n    scanf("%d", &x);\n    fact = 1;\n    while (x > 0) {\n        fact = fact * x;\n        x = x - 1;\n    }\n    printf("%d", fact);\n    return 0;\n}`,
        'ejemplo.py': `x = int(input())\nfact = 1\nwhile x > 0:\n    fact = fact * x\n    x = x - 1\nprint(fact)\n`,
        'ejemplo.html': `<!DOCTYPE html>\n<html>\n<body>\n  <h1>IDE Indomito</h1>\n  <p>Vista previa HTML en vivo</p>\n</body>\n</html>`
    };
    const codigo = ejemplos[nombre];
    if (!codigo) return;
    const ruta = '/' + nombre;
    if (typeof VirtualFS !== 'undefined') {
        VirtualFS.guardarArchivo(ruta, codigo);
    }
    if (typeof TabManager !== 'undefined') {
        TabManager.open(ruta, nombre, codigo, true);
    } else {
        const editor = document.getElementById('editor');
        if (editor) {
            editor.value = codigo;
            if (typeof setFilename === 'function') setFilename(ruta);
            if (typeof handleInput === 'function') handleInput();
        }
    }
    if (typeof cargarExplorador === 'function') cargarExplorador('/');
    compilarFase('lexico');
}

// Exposición global
window.compilarFase = compilarFase;
window.autoCompilarEnTiempoReal = autoCompilarEnTiempoReal;
window.resetearUltimoCodigoCompilado = resetearUltimoCodigoCompilado;
window.showRightPanel = showRightPanel;
window.showBottomPanel = showBottomPanel;
window.toggleExpandirArbol = toggleExpandirArbol;
window.toggleAmpliarSintactico = toggleAmpliarSintactico;
window.exportarSintactico = exportarSintactico;
window.exportarSemantico = exportarSemantico;
window.copiarCodigoIntermedio = copiarCodigoIntermedio;
window.getLexicalClass = getLexicalClass;
window.cambiarSubTabIntermedio = cambiarSubTabIntermedio;
window.descargarTmCode = descargarTmCode;
window.iniciarPasoAPasoTM = iniciarPasoAPasoTM;
window.avanzarPasoTM = avanzarPasoTM;
window.simularPilaUnidad3 = simularPilaUnidad3;
window.agregarObjetoHeapUnidad3 = agregarObjetoHeapUnidad3;
window.reiniciarHeapUnidad3 = reiniciarHeapUnidad3;
window.ejecutarGCUnidad3 = ejecutarGCUnidad3;
window.cambiarModoLenguaje = cambiarModoLenguaje;
window.cargarEjemploRapido = cargarEjemploRapido;
window.revisarTodoParaMaestra = revisarTodoParaMaestra;
window.leerEntradasTM = leerEntradasTM;
window.syncDefaultInputsForFile = syncDefaultInputsForFile;
