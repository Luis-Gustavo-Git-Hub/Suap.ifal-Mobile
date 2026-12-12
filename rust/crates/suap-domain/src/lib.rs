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

/// Situação acadêmica normalizada para apresentação e filtros.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AcademicStatus {
    Approved,
    Ongoing,
    AtRisk,
    Recovery,
    Other,
}

/// Dados necessários do boletim para calcular estatísticas.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Subject {
    /// Identificador estável, derivado da URL ou do nome da disciplina.
    pub id: String,
    pub name: String,
    pub url: String,
    pub grades: [Option<String>; 4],
    pub class_grades: [Option<String>; 4],
    pub final_recovery: Option<String>,
    /// Média final informada pelo SUAP, quando disponível.
    pub final_grade: Option<String>,
    pub absences: Option<String>,
    pub status: String,
    pub detail_url: String,
    pub is_favorite: bool,
}

/// Totais globais exibidos no rodapé do boletim do SUAP.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct BulletinMetrics {
    pub global_frequency: Option<String>,
    pub global_absences: Option<String>,
    pub total_classes: Option<String>,
    pub passed_classes: Option<String>,
    pub student_average: Option<String>,
    pub class_average: Option<String>,
}

/// Aula exibida na grade semanal do SUAP.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ScheduleEntry {
    pub id: String,
    pub day_of_week: String,
    pub time_slot: String,
    pub shift: String,
    pub subject_code: String,
    pub subject_name: String,
    pub teacher: String,
    pub room: String,
}

/// Diário vinculado à grade de aulas do estudante.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DiaryEntry {
    pub code: String,
    pub component: String,
    pub teacher: String,
    pub room: String,
    pub schedule_code: String,
}

/// A student-edited local contact for a teacher discovered in SUAP data.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TeacherContact {
    pub name: String,
    pub email: String,
}

/// A downloadable document linked from a SUAP discipline page.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SubjectMaterial {
    pub title: String,
    pub url: String,
    pub date: String,
}

/// A lesson row from the history tab of a SUAP discipline page.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SubjectClassEntry {
    pub id: String,
    pub date: String,
    pub stage: String,
    pub class_count: String,
    pub absences: String,
    pub content: String,
    pub teacher: String,
}

/// Mensagem recebida na caixa de avisos do SUAP.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Notice {
    pub id: String,
    pub sender: String,
    pub subject: String,
    pub date: String,
    pub is_read: bool,
    pub detail_url: String,
}

/// File linked from a SUAP notice detail page.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct NoticeAttachment {
    pub name: String,
    pub url: String,
}

/// Full message body and official attachments loaded on explicit user action.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct NoticeDetail {
    pub content: String,
    pub attachments: Vec<NoticeAttachment>,
}

/// Avaliação acadêmica extraída do calendário oficial do SUAP.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct EvaluationEntry {
    pub id: String,
    pub subject_name: String,
    pub title: String,
    pub date: String,
    pub time_or_detail: String,
}

/// Evento institucional exibido no calendário acadêmico do SUAP.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct AcademicEvent {
    pub id: String,
    pub date_info: String,
    pub description: String,
    /// Datas em formato ISO 8601 (`AAAA-MM-DD`) para ordenação local.
    pub start_date: String,
    pub end_date: String,
}

/// A date on which a student can register attendance at the IFAL cafeteria.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct MealOption {
    pub id: String,
    pub name: String,
    pub date: String,
    pub checked: bool,
    pub disabled: bool,
}

/// Merges a refreshed bulletin with locally stored subject state.
///
/// An empty response is treated as an invalid/unknown refresh and keeps the
/// existing cache. For a non-empty response, only returned subjects remain;
/// favorites, URLs, detail links, and class averages survive missing fields.
pub fn merge_subjects(existing: &[Subject], incoming: &[Subject]) -> Vec<Subject> {
    if incoming.is_empty() {
        return existing.to_vec();
    }

    let mut existing_name_counts = std::collections::HashMap::new();
    for subject in existing {
        *existing_name_counts
            .entry(normalized_subject_name(&subject.name))
            .or_insert(0usize) += 1;
    }
    let mut incoming_name_counts = std::collections::HashMap::new();
    for subject in incoming {
        *incoming_name_counts
            .entry(normalized_subject_name(&subject.name))
            .or_insert(0usize) += 1;
    }

    incoming
        .iter()
        .cloned()
        .map(|mut subject| {
            if subject.id.trim().is_empty() {
                subject.id = stable_subject_id(&subject.name, &subject.url);
            }

            let incoming_name = normalized_subject_name(&subject.name);
            let previous = existing
                .iter()
                .find(|old| old.id == subject.id)
                .or_else(|| {
                    existing
                        .iter()
                        .find(|old| stable_subject_id(&old.name, &old.url) == subject.id)
                })
                .or_else(|| {
                    let unambiguous = existing_name_counts.get(&incoming_name) == Some(&1)
                        && incoming_name_counts.get(&incoming_name) == Some(&1);
                    unambiguous
                        .then(|| {
                            existing
                                .iter()
                                .find(|old| normalized_subject_name(&old.name) == incoming_name)
                        })
                        .flatten()
                });

            if let Some(previous) = previous {
                subject.is_favorite = previous.is_favorite;
                subject.url = keep_nonblank(subject.url, &previous.url);
                subject.detail_url = keep_nonblank(subject.detail_url, &previous.detail_url);
                for (new_grade, old_grade) in subject
                    .class_grades
                    .iter_mut()
                    .zip(previous.class_grades.iter())
                {
                    if new_grade
                        .as_deref()
                        .map_or(true, |value| value.trim().is_empty())
                    {
                        *new_grade = old_grade.clone();
                    }
                }
            }

            subject
        })
        .collect()
}

fn stable_subject_id(name: &str, url: &str) -> String {
    let url = url.trim();
    if url.is_empty() {
        name.trim().to_owned()
    } else {
        url.to_owned()
    }
}

fn normalized_subject_name(name: &str) -> String {
    name.trim().to_lowercase()
}

fn keep_nonblank(incoming: String, previous: &str) -> String {
    if incoming.trim().is_empty() {
        previous.to_owned()
    } else {
        incoming
    }
}

/// Estatísticas derivadas de uma disciplina.
#[derive(Clone, Debug, PartialEq)]
pub struct SubjectStatistics {
    pub subject: Subject,
    pub grades: [Option<f64>; 4],
    pub class_grades: [Option<f64>; 4],
    pub average: Option<f64>,
    pub semester: bool,
    pub absences: i32,
    pub status: AcademicStatus,
    pub needed_average: Option<f64>,
    pub best_case_average: f64,
    pub worst_case_average: f64,
    pub xp: i32,
}

/// Média de estudantes e turma para uma etapa.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StageStatistics {
    pub stage: usize,
    pub student_average: Option<f64>,
    pub class_average: Option<f64>,
}

/// Resumo calculado sem dependência de UI ou armazenamento.
#[derive(Clone, Debug, PartialEq)]
pub struct StatisticsSnapshot {
    pub subjects: Vec<SubjectStatistics>,
    pub stages: [StageStatistics; 4],
    pub overall_average: Option<f64>,
    pub class_average: Option<f64>,
    pub global_frequency: Option<f64>,
    pub global_absences: Option<i32>,
    pub total_classes: Option<i32>,
    pub passed_classes: Option<i32>,
    pub approved_count: usize,
    pub ongoing_count: usize,
    pub at_risk_count: usize,
    pub recovery_count: usize,
    pub above_class_percent: Option<f64>,
    pub total_xp: i32,
    pub level: u8,
}

impl StatisticsSnapshot {
    /// Informa se há disciplinas no resumo.
    pub fn has_data(&self) -> bool {
        !self.subjects.is_empty()
    }
}

/// Calcula o resumo das disciplinas e da frequência a partir dos dados disponíveis.
pub fn calculate_statistics(
    subjects: &[Subject],
    global_frequency: Option<&str>,
    global_absences: Option<&str>,
    total_classes: Option<&str>,
    passed_classes: Option<&str>,
) -> StatisticsSnapshot {
    let rows: Vec<_> = subjects.iter().map(subject_statistics).collect();
    let averages: Vec<_> = rows.iter().filter_map(|row| row.average).collect();
    let class_averages: Vec<_> = rows
        .iter()
        .filter_map(|row| {
            average(
                &row.class_grades
                    .iter()
                    .flatten()
                    .copied()
                    .collect::<Vec<_>>(),
            )
        })
        .collect();
    let stages = std::array::from_fn(|index| StageStatistics {
        stage: index + 1,
        student_average: average(
            &rows
                .iter()
                .filter_map(|row| row.grades[index])
                .collect::<Vec<_>>(),
        ),
        class_average: average(
            &rows
                .iter()
                .filter_map(|row| row.class_grades[index])
                .collect::<Vec<_>>(),
        ),
    });
    let pairs: Vec<_> = rows
        .iter()
        .flat_map(|row| {
            row.grades
                .iter()
                .zip(row.class_grades.iter())
                .filter_map(|(student, classroom)| Some(((*student)?, (*classroom)?)))
        })
        .collect();
    let absences = parse_nonnegative(global_absences);
    let passed = parse_positive(passed_classes);
    let frequency = parse_percent(global_frequency).or_else(|| {
        let (Some(absences), Some(total)) = (absences, passed) else {
            return None;
        };
        Some(((total - absences).max(0) as f64 / total as f64 * 100.0).clamp(0.0, 100.0))
    });
    let total_xp = rows.iter().map(|row| row.xp).sum();
    StatisticsSnapshot {
        subjects: rows.clone(),
        stages,
        overall_average: average(&averages),
        class_average: average(&class_averages),
        global_frequency: frequency,
        global_absences: absences,
        total_classes: parse_positive(total_classes),
        passed_classes: passed,
        approved_count: rows
            .iter()
            .filter(|row| row.status == AcademicStatus::Approved)
            .count(),
        ongoing_count: rows
            .iter()
            .filter(|row| row.status == AcademicStatus::Ongoing)
            .count(),
        at_risk_count: rows
            .iter()
            .filter(|row| row.status == AcademicStatus::AtRisk)
            .count(),
        recovery_count: rows
            .iter()
            .filter(|row| row.status == AcademicStatus::Recovery)
            .count(),
        above_class_percent: (!pairs.is_empty()).then(|| {
            pairs
                .iter()
                .filter(|(student, classroom)| student > classroom)
                .count() as f64
                * 100.0
                / pairs.len() as f64
        }),
        total_xp,
        level: calculate_level(total_xp),
    }
}

/// Calcula a nota média necessária para uma disciplina.
pub fn required_average(subject: &Subject, target: f64) -> Option<f64> {
    let mut grades = subject
        .grades
        .each_ref()
        .map(|grade| parse_grade(grade.as_deref()));
    if let Some(recovery) = parse_grade(subject.final_recovery.as_deref()) {
        grades = apply_recovery_grades(grades, Some(recovery));
    }
    grades = grades.map(|grade| grade.filter(|value| *value <= MAX_GRADE_SCALE));
    if grades.iter().all(Option::is_none) {
        return Some(target.clamp(0.0, MAX_GRADE_SCALE));
    }
    let semester = is_semester(&subject.status, &grades);
    let completed = if semester {
        grades[..2].iter().all(Option::is_some)
    } else {
        grades.iter().all(Option::is_some)
    };
    if completed {
        return None;
    }
    Some(calculate_points_needed(grades, semester, target))
}

fn subject_statistics(subject: &Subject) -> SubjectStatistics {
    let raw = subject
        .grades
        .each_ref()
        .map(|grade| parse_grade(grade.as_deref()));
    let mut grades = apply_recovery_grades(raw, parse_grade(subject.final_recovery.as_deref()));
    grades = grades.map(|grade| grade.filter(|value| *value <= MAX_GRADE_SCALE));
    let class_grades = subject
        .class_grades
        .each_ref()
        .map(|grade| parse_grade(grade.as_deref()).filter(|value| *value <= MAX_GRADE_SCALE));
    let semester = is_semester(&subject.status, &grades);
    let average_grade = grades
        .iter()
        .any(Option::is_some)
        .then(|| calculate_weighted_average(grades, semester));
    let completed = if semester {
        grades[..2].iter().all(Option::is_some)
    } else {
        grades.iter().all(Option::is_some)
    };
    let needed_average =
        (!completed).then(|| calculate_points_needed(grades, semester, PASSING_AVERAGE));
    let projected = |remaining| {
        calculate_weighted_average(
            [
                Some(grades[0].unwrap_or(remaining)),
                Some(grades[1].unwrap_or(remaining)),
                if semester {
                    None
                } else {
                    Some(grades[2].unwrap_or(remaining))
                },
                if semester {
                    None
                } else {
                    Some(grades[3].unwrap_or(remaining))
                },
            ],
            semester,
        )
    };
    let xp = calculate_subject_xp(grades);
    SubjectStatistics {
        subject: subject.clone(),
        grades,
        class_grades,
        average: average_grade,
        semester,
        absences: parse_nonnegative(subject.absences.as_deref()).unwrap_or(0),
        status: classify_status(&subject.status, average_grade, completed),
        needed_average,
        best_case_average: projected(MAX_GRADE_SCALE),
        worst_case_average: projected(0.0),
        xp,
    }
}

fn is_semester(status: &str, grades: &[Option<f64>; 4]) -> bool {
    let status_lower = status.to_lowercase();
    ["consolidado", "aprovado", "reprovado"]
        .iter()
        .any(|term| status_lower.contains(term))
        || (grades[2].is_none()
            && grades[3].is_none()
            && grades[..2].iter().filter(|grade| grade.is_some()).count() == 2
            && !status_lower.contains("cursando"))
}

fn classify_status(status: &str, average: Option<f64>, completed: bool) -> AcademicStatus {
    let status = status.to_lowercase();
    if status.contains("recuper") || status.contains("exame") {
        AcademicStatus::Recovery
    } else if status.contains("aprov")
        || (completed && average.is_some_and(|value| value >= PASSING_AVERAGE))
    {
        AcademicStatus::Approved
    } else if status.contains("reprov")
        || (average.is_some_and(|value| value < PASSING_AVERAGE) && !completed)
    {
        AcademicStatus::AtRisk
    } else if average.is_some() && !completed {
        AcademicStatus::Ongoing
    } else {
        AcademicStatus::Other
    }
}

fn parse_percent(value: Option<&str>) -> Option<f64> {
    let text = value?;
    let start = text.find(|character: char| character.is_ascii_digit())?;
    let suffix = &text[start..];
    let end = suffix
        .find(|character: char| {
            !(character.is_ascii_digit() || character == '.' || character == ',')
        })
        .unwrap_or(suffix.len());
    let number = suffix[..end].replace(',', ".").parse::<f64>().ok()?;
    (0.0..=100.0).contains(&number).then_some(number)
}

fn parse_nonnegative(value: Option<&str>) -> Option<i32> {
    value?.parse::<i32>().ok().filter(|number| *number >= 0)
}

fn parse_positive(value: Option<&str>) -> Option<i32> {
    value?.parse::<i32>().ok().filter(|number| *number > 0)
}

fn average(values: &[f64]) -> Option<f64> {
    (!values.is_empty()).then(|| values.iter().sum::<f64>() / values.len() as f64)
}
