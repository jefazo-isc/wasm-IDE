/**
 * IDE Indómito - Selector de Lenguaje por Extensión de Archivo
 */
const LanguageMode = {
    current: 'c',
    manualOverride: false,

    fromExtension(filename) {
        const lower = String(filename || '').trim().toLowerCase();
        if (lower.endsWith('.indomito')) return 'c';
        if (lower.endsWith('.tny')) return 'tiny';
        if (lower.endsWith('.py')) return 'python';
        if (lower.endsWith('.rb')) return 'ruby';
        if (lower.endsWith('.html') || lower.endsWith('.htm')) return 'html';
        return 'c';
    },

    syncFromFilename(filename) {
        this.manualOverride = false;
        const mode = this.fromExtension(filename);
        this.setMode(mode, false);
        return mode;
    },

    setMode(mode, isManual = false) {
        const normalized = String(mode || '').trim().toLowerCase() === 'indomito' ? 'c' : String(mode || '').trim().toLowerCase();
        const valid = ['c', 'tiny', 'python', 'ruby', 'html'];
        this.current = valid.includes(normalized) ? normalized : 'c';
        this.manualOverride = Boolean(isManual);
        if (typeof document !== 'undefined') {
            const sel = document.getElementById('lang_mode_selector');
            if (sel && sel.value !== this.current) {
                sel.value = this.current;
            }
        }
        return this.current;
    },

    getMode() {
        if (!this.manualOverride && typeof document !== 'undefined') {
            const fileEl = document.getElementById('current_filename');
            if (fileEl && fileEl.value) {
                this.current = this.fromExtension(fileEl.value);
                const sel = document.getElementById('lang_mode_selector');
                if (sel && sel.value !== this.current) {
                    sel.value = this.current;
                }
            }
        }
        return this.current;
    },

    getDisplayName(filename = null) {
        const mode = this.getMode();
        if (mode === 'c') {
            const fname = filename !== null
                ? String(filename)
                : (typeof document !== 'undefined' && document.getElementById('current_filename')
                    ? document.getElementById('current_filename').value
                    : '');
            if (String(fname || '').trim().toLowerCase().endsWith('.indomito')) {
                return 'INDÓMITO';
            }
            return 'INDÓMITO / C';
        }
        return mode.toUpperCase();
    }
};

if (typeof window !== 'undefined') {
    window.LanguageMode = LanguageMode;
}
