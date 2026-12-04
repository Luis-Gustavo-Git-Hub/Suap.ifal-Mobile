//! Regras acadêmicas puras compartilháveis entre as interfaces mobile.

/// Média necessária para aprovação direta.
pub const PASSING_AVERAGE: f64 = 6.0;
/// Média consolidada necessária após o exame final.
pub const FINAL_EXAM_PASSING_AVERAGE: f64 = 5.0;
/// Escala máxima usada na fórmula do exame.
pub const MAX_GRADE_SCALE: f64 = 10.0;

/// Interpreta notas textuais do SUAP, aceitando vírgula decimal.
pub fn parse_grade(input: Option<&str>) -> Option<f64> {
    let value = input?.trim();
    if value.is_empty() || ["-", "--", "N/A", "null"].contains(&value) {
        return None;
    }
    let parsed = value.replace(',', ".").parse::<f64>().ok()?;
    if !parsed.is_finite() {
        return None;
    }
    Some(parsed.max(0.0))
}

/// Formata uma nota com no máximo uma casa decimal.
pub fn format_grade(value: Option<f64>) -> String {
    let Some(value) = value else {
        return "-".to_owned();
    };
    let rounded = (value * 10.0).round() / 10.0;
    if rounded.fract() == 0.0 {
        format!("{rounded:.0}")
    } else {
        rounded.to_string()
    }
}

/// Aplica recuperação final à menor etapa, quando a nota de recuperação for maior.
pub fn apply_recovery_grades(grades: [Option<f64>; 4], recovery: Option<f64>) -> [Option<f64>; 4] {
    let Some(recovery) = recovery.filter(|grade| *grade > 0.0) else {
        return grades;
    };
    let lowest = grades
        .iter()
        .enumerate()
        .min_by(|(_, left), (_, right)| left.unwrap_or(0.0).total_cmp(&right.unwrap_or(0.0)))
        .map(|(index, _)| index);
    if let Some(index) = lowest {
        if recovery > grades[index].unwrap_or(0.0) {
            let mut updated = grades;
            updated[index] = Some(recovery);
            return updated;
        }
    }
    grades
}

/// Calcula média ponderada anual (2/2/3/3) ou semestral (2/2).
pub fn calculate_weighted_average(grades: [Option<f64>; 4], semester: bool) -> f64 {
    let weights = [2.0, 2.0, 3.0, 3.0];
    let count = if semester { 2 } else { 4 };
    let (sum, total) = grades[..count]
        .iter()
        .zip(weights[..count].iter())
        .filter_map(|(grade, weight)| grade.map(|grade| (grade * weight, weight)))
        .fold((0.0, 0.0), |(sum, total), (part, weight)| {
            (sum + part, total + weight)
        });
    if total == 0.0 {
        0.0
    } else {
        (sum / total * 10.0).round() / 10.0
    }
}

/// Calcula a nota média necessária nas etapas restantes.
pub fn calculate_points_needed(grades: [Option<f64>; 4], semester: bool, target: f64) -> f64 {
    let weights = [2.0, 2.0, 3.0, 3.0];
    let count = if semester { 2 } else { 4 };
    let (sum, used_weight) = grades[..count]
        .iter()
        .zip(weights[..count].iter())
        .filter_map(|(grade, weight)| grade.map(|grade| (grade * weight, weight)))
        .fold((0.0, 0.0), |(sum, total), (part, weight)| {
            (sum + part, total + weight)
        });
    if used_weight == 0.0 {
        return target;
    }
    let total_weight: f64 = weights[..count].iter().sum();
    let remaining = total_weight - used_weight;
    let needed = if remaining > 0.0 {
        ((total_weight * target - sum).max(0.0)) / remaining
    } else {
        (target - calculate_weighted_average(grades, semester)).max(0.0)
    };
    (needed * 10.0).round() / 10.0
}

/// Calcula a menor nota do exame final para atingir a média alvo.
pub fn calculate_final_exam_needed(current_average: f64, target: f64) -> f64 {
    if current_average >= PASSING_AVERAGE {
        return 0.0;
    }
    if current_average < 0.0 {
        return MAX_GRADE_SCALE;
    }
    (((target * 10.0 - current_average * 6.0) / 4.0).clamp(0.0, MAX_GRADE_SCALE) * 10.0).round()
        / 10.0
}

/// Calcula média consolidada depois do exame final.
pub fn calculate_average_with_final_exam(current_average: f64, exam_grade: f64) -> f64 {
    ((current_average * 6.0 + exam_grade * 4.0) / 10.0 * 10.0).round() / 10.0
}

/// Converte nota em pontos de experiência.
pub fn normalize_grade_to_xp(grade: Option<f64>) -> f64 {
    match grade {
        Some(value) if value > 0.0 && value <= MAX_GRADE_SCALE => value * 10.0,
        Some(value) if value > MAX_GRADE_SCALE => value,
        _ => 0.0,
    }
}

/// Calcula XP de uma disciplina a partir das quatro etapas.
pub fn calculate_subject_xp(grades: [Option<f64>; 4]) -> i32 {
    grades.into_iter().map(normalize_grade_to_xp).sum::<f64>() as i32
}

/// Calcula nível conforme o XP acumulado.
pub fn calculate_level(xp: i32) -> u8 {
    match xp {
        320.. => 5,
        230..=319 => 4,
        140..=229 => 3,
        70..=139 => 2,
        _ => 1,
    }
}
