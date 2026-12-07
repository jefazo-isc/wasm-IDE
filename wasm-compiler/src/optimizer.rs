use serde::{Serialize, Deserialize};
use std::collections::{HashMap, HashSet};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BasicBlock {
    pub id: String,
    pub instrucciones: Vec<String>,
    pub sucesores: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OptimizationReport {
    pub success: bool,
    pub bloques_basicos: Vec<BasicBlock>,
    pub ciclos: Vec<String>,
    pub tac_optimizado: String,
    pub mejoras: Vec<String>,
    pub instrucciones_antes: usize,
    pub instrucciones_despues: usize,
}

#[derive(Clone, Copy, Debug)]
enum ConstVal {
    Int(i64),
    Float(f64),
}

impl ConstVal {
    fn parse(s: &str) -> Option<Self> {
        if s.contains('.') {
            s.parse::<f64>().ok().map(ConstVal::Float)
        } else {
            s.parse::<i64>().ok().map(ConstVal::Int)
        }
    }

    fn as_f64(&self) -> f64 {
        match *self {
            ConstVal::Int(v) => v as f64,
            ConstVal::Float(f) => f,
        }
    }

    fn format(&self) -> String {
        match *self {
            ConstVal::Int(v) => v.to_string(),
            ConstVal::Float(f) => {
                if !f.is_finite() {
                    f.to_string()
                } else if f.fract() == 0.0 && f.abs() < 9e15 {
                    format!("{}.0", f as i64)
                } else {
                    let r = (f * 1_000_000_000_000.0).round() / 1_000_000_000_000.0;
                    if r == 0.0 && f != 0.0 {
                        format!("{}", f)
                    } else if r.fract() == 0.0 && r.abs() < 9e15 {
                        format!("{}.0", r as i64)
                    } else {
                        format!("{}", r)
                    }
                }
            }
        }
    }
}

fn limpiar_prefijo_unario(tok: &str) -> &str {
    tok.trim_start_matches(|c| c == '-' || c == '!' || c == '+')
}

fn invalidar_cse(cse: &mut HashMap<String, String>, var: &str) {
    cse.retain(|expr, prev| {
        prev != var && !expr.split_whitespace().any(|tok| limpiar_prefijo_unario(tok) == var)
    });
}

pub fn optimizar_tac(tac: &str) -> OptimizationReport {
    let mut insts: Vec<String> = tac
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty() && !l.starts_with(';') && !l.starts_with("---") && !l.starts_with("Generación finalizada"))
        .collect();

    let instrucciones_antes = insts.len();
    let mut mejoras: Vec<String> = Vec::new();
    let mut constantes: HashMap<String, ConstVal> = HashMap::new();
    let mut cse: HashMap<String, String> = HashMap::new();

    let mut pas1 = Vec::new();
    for line in &insts {
        if line.ends_with(':') || line.starts_with("label ") {
            constantes.clear();
            cse.clear();
            pas1.push(line.clone());
            continue;
        }
        if let Some(var) = line.strip_prefix("READ ").or_else(|| line.strip_prefix("read ")) {
            let v = var.trim();
            constantes.remove(v);
            invalidar_cse(&mut cse, v);
            pas1.push(line.clone());
            continue;
        }
        if line.starts_with("WRITE ")
            || line.starts_with("write ")
            || line.starts_with("if ")
            || line.starts_with("if_false ")
            || line.starts_with("goto ")
            || line == "halt"
        {
            pas1.push(line.clone());
            continue;
        }
        if let Some((lhs, rhs)) = line.split_once(" = ") {
            let lhs = lhs.trim();
            let parts: Vec<&str> = rhs.trim().split_whitespace().collect();
            if parts.len() == 1 {
                let raw_tok = parts[0];
                // Plegado unario `-x` si x es constante
                if let Some(inner) = raw_tok.strip_prefix('-') {
                    if let Some(&cv) = constantes.get(inner) {
                        let neg = match cv {
                            ConstVal::Int(v) => ConstVal::Int(-v),
                            ConstVal::Float(f) => ConstVal::Float(-f),
                        };
                        let neg_s = neg.format();
                        constantes.insert(lhs.to_string(), neg);
                        invalidar_cse(&mut cse, lhs);
                        mejoras.push(format!("Plegado unario: '{} = -{}' -> '{} = {}'", lhs, inner, lhs, neg_s));
                        pas1.push(format!("{} = {}", lhs, neg_s));
                        continue;
                    }
                }
                let rhs_val = constantes
                    .get(raw_tok)
                    .map(|v| v.format())
                    .unwrap_or_else(|| raw_tok.to_string());
                if lhs == rhs_val {
                    mejoras.push(format!("Mirilla: eliminada copia redundante '{} = {}'", lhs, rhs_val));
                    continue;
                }
                if let Some(v) = ConstVal::parse(&rhs_val) {
                    constantes.insert(lhs.to_string(), v);
                } else {
                    constantes.remove(lhs);
                }
                invalidar_cse(&mut cse, lhs);
                pas1.push(format!("{} = {}", lhs, rhs_val));
            } else if parts.len() == 2 && (parts[0] == "int_to_float" || parts[0] == "float_to_int") {
                let conv_op = parts[0];
                let arg = constantes
                    .get(parts[1])
                    .map(|v| v.format())
                    .unwrap_or_else(|| parts[1].to_string());
                if let Some(cv) = ConstVal::parse(&arg) {
                    let folded = if conv_op == "int_to_float" {
                        ConstVal::Float(cv.as_f64())
                    } else {
                        ConstVal::Int(cv.as_f64().trunc() as i64)
                    };
                    let folded_s = folded.format();
                    constantes.insert(lhs.to_string(), folded);
                    invalidar_cse(&mut cse, lhs);
                    mejoras.push(format!(
                        "Plegado de conversión: '{} = {} {}' -> '{} = {}'",
                        lhs, conv_op, arg, lhs, folded_s
                    ));
                    pas1.push(format!("{} = {}", lhs, folded_s));
                    continue;
                }
                let expr_key = format!("{} {}", conv_op, arg);
                if let Some(prev_var) = cse.get(&expr_key).cloned() {
                    if prev_var != lhs {
                        mejoras.push(format!("Subexpresión común (CSE): '{}' reutiliza '{}'", expr_key, prev_var));
                        invalidar_cse(&mut cse, lhs);
                        constantes.remove(lhs);
                        pas1.push(format!("{} = {}", lhs, prev_var));
                        continue;
                    }
                }
                invalidar_cse(&mut cse, lhs);
                cse.insert(expr_key, lhs.to_string());
                constantes.remove(lhs);
                pas1.push(format!("{} = {} {}", lhs, conv_op, arg));
            } else if parts.len() == 3 {
                let a = constantes.get(parts[0]).map(|v| v.format()).unwrap_or_else(|| parts[0].to_string());
                let op = parts[1];
                let b = constantes.get(parts[2]).map(|v| v.format()).unwrap_or_else(|| parts[2].to_string());

                // Plegado de constantes (int y float)
                if let (Some(va), Some(vb)) = (ConstVal::parse(&a), ConstVal::parse(&b)) {
                    let folded: Option<ConstVal> = match (va, vb) {
                        (ConstVal::Int(ia), ConstVal::Int(ib)) => match op {
                            "+" => Some(ConstVal::Int(ia.wrapping_add(ib))),
                            "-" => Some(ConstVal::Int(ia.wrapping_sub(ib))),
                            "*" => Some(ConstVal::Int(ia.wrapping_mul(ib))),
                            "/" | "//" if ib != 0 => Some(ConstVal::Int(ia / ib)),
                            "%" if ib != 0 => Some(ConstVal::Int(ia % ib)),
                            "^" if ib >= 0 && ib <= 30 => Some(ConstVal::Int(ia.wrapping_pow(ib as u32))),
                            "<" => Some(ConstVal::Int(if ia < ib { 1 } else { 0 })),
                            "<=" => Some(ConstVal::Int(if ia <= ib { 1 } else { 0 })),
                            ">" => Some(ConstVal::Int(if ia > ib { 1 } else { 0 })),
                            ">=" => Some(ConstVal::Int(if ia >= ib { 1 } else { 0 })),
                            "==" | "===" => Some(ConstVal::Int(if ia == ib { 1 } else { 0 })),
                            "!=" => Some(ConstVal::Int(if ia != ib { 1 } else { 0 })),
                            "<=>" => Some(ConstVal::Int(if ia < ib { -1 } else if ia > ib { 1 } else { 0 })),
                            _ => None,
                        },
                        _ => {
                            let fa = va.as_f64();
                            let fb = vb.as_f64();
                            match op {
                                "+" => Some(ConstVal::Float(fa + fb)),
                                "-" => Some(ConstVal::Float(fa - fb)),
                                "*" => Some(ConstVal::Float(fa * fb)),
                                "/" if fb != 0.0 => Some(ConstVal::Float(fa / fb)),
                                "//" if fb != 0.0 => Some(ConstVal::Float((fa / fb).floor())),
                                "^" => Some(ConstVal::Float(fa.powf(fb))),
                                "<" => Some(ConstVal::Int(if fa < fb { 1 } else { 0 })),
                                "<=" => Some(ConstVal::Int(if fa <= fb { 1 } else { 0 })),
                                ">" => Some(ConstVal::Int(if fa > fb { 1 } else { 0 })),
                                ">=" => Some(ConstVal::Int(if fa >= fb { 1 } else { 0 })),
                                "==" | "===" => Some(ConstVal::Int(if fa == fb { 1 } else { 0 })),
                                "!=" => Some(ConstVal::Int(if fa != fb { 1 } else { 0 })),
                                "<=>" => Some(ConstVal::Int(if fa < fb { -1 } else if fa > fb { 1 } else { 0 })),
                                _ => None,
                            }
                        }
                    };
                    if let Some(r) = folded {
                        let r_s = r.format();
                        constantes.insert(lhs.to_string(), r);
                        invalidar_cse(&mut cse, lhs);
                        mejoras.push(format!("Plegado de constantes: '{} = {} {} {}' -> '{} = {}'", lhs, a, op, b, lhs, r_s));
                        pas1.push(format!("{} = {}", lhs, r_s));
                        continue;
                    }
                }

                // Identidades algebraicas (Mirilla, enteras y flotantes)
                if (op == "+" && (b == "0" || b == "0.0"))
                    || (op == "-" && (b == "0" || b == "0.0"))
                    || (op == "*" && (b == "1" || b == "1.0"))
                    || (op == "/" && (b == "1" || b == "1.0"))
                {
                    mejoras.push(format!("Identidad algebraica: '{} = {} {} {}' -> '{} = {}'", lhs, a, op, b, lhs, a));
                    invalidar_cse(&mut cse, lhs);
                    constantes.remove(lhs);
                    pas1.push(format!("{} = {}", lhs, a));
                    continue;
                }
                if (op == "+" && (a == "0" || a == "0.0")) || (op == "*" && (a == "1" || a == "1.0")) {
                    mejoras.push(format!("Identidad algebraica: '{} = {} {} {}' -> '{} = {}'", lhs, a, op, b, lhs, b));
                    invalidar_cse(&mut cse, lhs);
                    constantes.remove(lhs);
                    pas1.push(format!("{} = {}", lhs, b));
                    continue;
                }
                if op == "*" && (a == "0" || b == "0" || a == "0.0" || b == "0.0") {
                    let es_f = a.contains('.') || b.contains('.');
                    let z_val = if es_f { ConstVal::Float(0.0) } else { ConstVal::Int(0) };
                    let z_s = z_val.format();
                    mejoras.push(format!("Anulación por cero: '{} = {} {} {}' -> '{} = {}'", lhs, a, op, b, lhs, z_s));
                    constantes.insert(lhs.to_string(), z_val);
                    invalidar_cse(&mut cse, lhs);
                    pas1.push(format!("{} = {}", lhs, z_s));
                    continue;
                }

                // Reducción de fuerza (Mirilla)
                if op == "*" && (b == "2" || b == "2.0") {
                    mejoras.push(format!("Reducción de fuerza: '{} = {} * {}' -> '{} = {} + {}'", lhs, a, b, lhs, a, a));
                    invalidar_cse(&mut cse, lhs);
                    constantes.remove(lhs);
                    pas1.push(format!("{} = {} + {}", lhs, a, a));
                    continue;
                }
                if op == "*" && (a == "2" || a == "2.0") {
                    mejoras.push(format!("Reducción de fuerza: '{} = {} * {}' -> '{} = {} + {}'", lhs, a, b, lhs, b, b));
                    invalidar_cse(&mut cse, lhs);
                    constantes.remove(lhs);
                    pas1.push(format!("{} = {} + {}", lhs, b, b));
                    continue;
                }
                if op == "^" && (b == "2" || b == "2.0") {
                    mejoras.push(format!("Reducción de fuerza: '{} = {} ^ {}' -> '{} = {} * {}'", lhs, a, b, lhs, a, a));
                    invalidar_cse(&mut cse, lhs);
                    constantes.remove(lhs);
                    pas1.push(format!("{} = {} * {}", lhs, a, a));
                    continue;
                }

                // Subexpresión común local (CSE)
                let expr_key = format!("{} {} {}", a, op, b);
                if let Some(prev_var) = cse.get(&expr_key).cloned() {
                    if prev_var != lhs {
                        mejoras.push(format!("Subexpresión común (CSE): '{}' reutiliza '{}'", expr_key, prev_var));
                        invalidar_cse(&mut cse, lhs);
                        constantes.remove(lhs);
                        pas1.push(format!("{} = {}", lhs, prev_var));
                        continue;
                    }
                }
                invalidar_cse(&mut cse, lhs);
                cse.insert(expr_key, lhs.to_string());
                constantes.remove(lhs);
                pas1.push(format!("{} = {} {} {}", lhs, a, op, b));
            } else {
                constantes.remove(lhs);
                invalidar_cse(&mut cse, lhs);
                pas1.push(line.clone());
            }
        } else {
            pas1.push(line.clone());
        }
    }

    // Mirilla: eliminar saltos redundantes `goto Lx` seguido inmediatamente de `Lx:` o `label Lx`
    let mut pas2 = Vec::new();
    let mut i = 0;
    while i < pas1.len() {
        if let Some(lbl) = pas1[i].strip_prefix("goto ") {
            if i + 1 < pas1.len() {
                let next = pas1[i + 1].trim();
                let target_colon = format!("{}:", lbl.trim());
                let target_label = format!("label {}", lbl.trim());
                if next == target_colon || next == target_label {
                    mejoras.push(format!("Mirilla: eliminado salto redundante 'goto {}' antes de '{}'", lbl.trim(), next));
                    i += 1;
                    continue;
                }
            }
        }
        pas2.push(pas1[i].clone());
        i += 1;
    }

    // Eliminación iterativa de temporales muertos (tN asignados y nunca leídos)
    insts = pas2;
    loop {
        let mut usados: HashSet<String> = HashSet::new();
        for line in &insts {
            if line.starts_with("WRITE ")
                || line.starts_with("write ")
                || line.starts_with("READ ")
                || line.starts_with("read ")
                || line.starts_with("if ")
                || line.starts_with("if_false ")
                || line.starts_with("goto ")
            {
                for tok in line.split_whitespace() {
                    usados.insert(tok.to_string());
                    let base = limpiar_prefijo_unario(tok);
                    if !base.is_empty() {
                        usados.insert(base.to_string());
                    }
                }
            } else if let Some((_, rhs)) = line.split_once(" = ") {
                for tok in rhs.split_whitespace() {
                    usados.insert(tok.to_string());
                    let base = limpiar_prefijo_unario(tok);
                    if !base.is_empty() {
                        usados.insert(base.to_string());
                    }
                }
            } else {
                for tok in line.split_whitespace() {
                    usados.insert(tok.to_string());
                    let base = limpiar_prefijo_unario(tok);
                    if !base.is_empty() {
                        usados.insert(base.to_string());
                    }
                }
            }
        }
        let mut removed_any = false;
        let mut next_insts = Vec::new();
        for line in insts {
            if let Some((lhs, _)) = line.split_once(" = ") {
                let lhs_t = lhs.trim();
                if lhs_t.starts_with('t') && lhs_t[1..].chars().all(|c| c.is_ascii_digit()) && !usados.contains(lhs_t) {
                    mejoras.push(format!("Código muerto: eliminada asignación a temporal no usado '{}'", lhs_t));
                    removed_any = true;
                    continue;
                }
            }
            next_insts.push(line);
        }
        insts = next_insts;
        if !removed_any {
            break;
        }
    }

    let (bloques_basicos, ciclos) = construir_bloques_y_ciclos(&insts);
    // Reensamblado de bloques básicos (Unidad IV 5.3)
    let tac_optimizado = bloques_basicos
        .iter()
        .flat_map(|b| b.instrucciones.iter().cloned())
        .collect::<Vec<_>>()
        .join("\n");
    let instrucciones_despues = bloques_basicos.iter().map(|b| b.instrucciones.len()).sum();

    OptimizationReport {
        success: true,
        bloques_basicos,
        ciclos,
        tac_optimizado,
        mejoras,
        instrucciones_antes,
        instrucciones_despues,
    }
}

fn construir_bloques_y_ciclos(insts: &[String]) -> (Vec<BasicBlock>, Vec<String>) {
    if insts.is_empty() {
        return (Vec::new(), Vec::new());
    }
    let mut lideres: HashSet<usize> = HashSet::new();
    lideres.insert(0);

    for (idx, line) in insts.iter().enumerate() {
        if line.ends_with(':') || line.starts_with("label ") {
            lideres.insert(idx);
        }
        if line.starts_with("goto ") || line.starts_with("if ") || line.starts_with("if_false ") || line == "halt" {
            if idx + 1 < insts.len() {
                lideres.insert(idx + 1);
            }
        }
    }

    let mut indices: Vec<usize> = lideres.into_iter().collect();
    indices.sort();

    let mut label_to_block: HashMap<String, usize> = HashMap::new();
    let mut blocks = Vec::new();

    for (b_idx, &start) in indices.iter().enumerate() {
        let end = if b_idx + 1 < indices.len() { indices[b_idx + 1] } else { insts.len() };
        let b_id = format!("B{}", b_idx);
        let slice = insts[start..end].to_vec();
        if let Some(first) = slice.first() {
            if first.ends_with(':') {
                label_to_block.insert(first.trim_end_matches(':').to_string(), b_idx);
            } else if let Some(lbl) = first.strip_prefix("label ") {
                label_to_block.insert(lbl.trim().to_string(), b_idx);
            }
        }
        blocks.push(BasicBlock {
            id: b_id,
            instrucciones: slice,
            sucesores: Vec::new(),
        });
    }

    let total = blocks.len();
    let mut ciclos = Vec::new();
    for i in 0..total {
        let last = blocks[i].instrucciones.last().cloned().unwrap_or_default();
        let mut succ_indices = Vec::new();
        if let Some(lbl) = last.strip_prefix("goto ") {
            if let Some(&target_idx) = label_to_block.get(lbl.trim()) {
                succ_indices.push(target_idx);
            }
        } else if last.contains(" goto ") {
            if let Some((_, lbl)) = last.split_once(" goto ") {
                if let Some(&target_idx) = label_to_block.get(lbl.trim()) {
                    succ_indices.push(target_idx);
                }
            }
            if i + 1 < total {
                succ_indices.push(i + 1);
            }
        } else if last != "halt" && i + 1 < total {
            succ_indices.push(i + 1);
        }
        for &target_idx in &succ_indices {
            if target_idx <= i {
                let rango: Vec<String> = (target_idx..=i).map(|k| blocks[k].id.clone()).collect();
                ciclos.push(format!(
                    "Arista de retroceso {} → {} (Ciclo: {})",
                    blocks[i].id,
                    blocks[target_idx].id,
                    rango.join(" → ")
                ));
            }
        }
        blocks[i].sucesores = succ_indices.into_iter().map(|idx| blocks[idx].id.clone()).collect();
    }

    (blocks, ciclos)
}
