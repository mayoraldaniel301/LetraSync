//! Lógica de LetraSync: construcción de cues, exportación a SRT, ASS, VTT y
//! karaoke ASS, proyectos JSON, importación de SRT y servidor axum.

use axum::{
    http::{header, StatusCode},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};

/// Página única de la app. Va incrustada en el binario.
const INDEX_HTML: &str = include_str!("../static/index.html");

// ---------------------------------------------------------------------------
// API v1 (se mantiene sin cambios)
// ---------------------------------------------------------------------------

/// Una frase de la letra con su tiempo de inicio y fin en milisegundos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cue {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
}

/// Construye los cues a partir de las frases y de las marcas de inicio (ms).
///
/// El fin de cada frase es el inicio de la frase siguiente.
/// El fin de la última frase es `end_ms` (normalmente la duración del audio).
/// Las frases sin marca se ignoran. El fin nunca es anterior al inicio.
pub fn build_cues(phrases: &[String], marks_ms: &[u64], end_ms: u64) -> Vec<Cue> {
    let n = phrases.len().min(marks_ms.len());
    let mut cues = Vec::with_capacity(n);
    for (i, phrase) in phrases.iter().take(n).enumerate() {
        let start_ms = marks_ms[i];
        let raw_end = if i + 1 < n {
            marks_ms[i + 1]
        } else {
            end_ms
        };
        cues.push(Cue {
            start_ms,
            end_ms: raw_end.max(start_ms),
            text: phrase.trim().to_string(),
        });
    }
    cues
}

/// Formatea milisegundos como tiempo SRT: `HH:MM:SS,mmm`.
pub fn srt_time(ms: u64) -> String {
    let hours = ms / 3_600_000;
    let minutes = (ms / 60_000) % 60;
    let seconds = (ms / 1000) % 60;
    let millis = ms % 1000;
    format!("{hours:02}:{minutes:02}:{seconds:02},{millis:03}")
}

/// Formatea milisegundos como tiempo ASS: `H:MM:SS.cc` (centésimas).
pub fn ass_time(ms: u64) -> String {
    let centis = ms / 10;
    let hours = centis / 360_000;
    let minutes = (centis / 6000) % 60;
    let seconds = (centis / 100) % 60;
    let cs = centis % 100;
    format!("{hours}:{minutes:02}:{seconds:02}.{cs:02}")
}

/// Genera el contenido de un archivo SRT.
///
/// Si no hay cues, devuelve una cadena vacía.
pub fn to_srt(cues: &[Cue]) -> String {
    let mut out = String::new();
    for (i, cue) in cues.iter().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        out.push_str(&format!(
            "{}\n{} --> {}\n{}\n",
            i + 1,
            srt_time(cue.start_ms),
            srt_time(cue.end_ms),
            cue.text.replace("\r\n", "\n").replace('\n', " ")
        ));
    }
    out
}

/// Cabecera y estilos del archivo ASS.
const ASS_HEADER: &str = "[Script Info]
Title: LetraSync
ScriptType: v4.00+
WrapStyle: 2
ScaledBorderAndShadow: yes
PlayResX: 1920
PlayResY: 1080

[V4+ Styles]
Format: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding
Style: Default,Arial,64,&H00FFFFFF,&H000000FF,&H00000000,&H80000000,0,0,0,0,100,100,0,0,1,3,1,2,60,60,60,1

[Events]
Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text
";

/// Genera el contenido de un archivo ASS.
///
/// Si no hay cues, devuelve una cadena vacía.
pub fn to_ass(cues: &[Cue]) -> String {
    if cues.is_empty() {
        return String::new();
    }
    let mut out = String::from(ASS_HEADER);
    for cue in cues {
        let text = cue.text.replace("\r\n", "\n").replace('\n', "\\N");
        out.push_str(&format!(
            "Dialogue: 0,{},{},Default,,0,0,0,,{}\n",
            ass_time(cue.start_ms),
            ass_time(cue.end_ms),
            text
        ));
    }
    out
}

// ---------------------------------------------------------------------------
// v2: proyecto (JSON), palabras, traducción y nuevos formatos
// ---------------------------------------------------------------------------

fn default_version() -> u32 {
    2
}

/// Proyecto completo de LetraSync. Es el formato del JSON exportado e importado.
///
/// Los tiempos van en milisegundos y SIN desplazamiento global aplicado:
/// `offset_ms` se suma a todos los tiempos al normalizar (`Project::normalize`),
/// y después queda en 0.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Project {
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default)]
    pub title: String,
    /// Modo de marcado de la interfaz: `"phrase"` o `"word"`. El servidor no lo interpreta.
    #[serde(default)]
    pub mode: String,
    #[serde(default)]
    pub duration_ms: u64,
    #[serde(default)]
    pub offset_ms: i64,
    #[serde(default)]
    pub cues: Vec<ProjectCue>,
}

/// Una frase del proyecto. `start_ms` a `None` significa "sin marcar".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProjectCue {
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub translation: String,
    #[serde(default)]
    pub start_ms: Option<u64>,
    #[serde(default)]
    pub end_ms: Option<u64>,
    #[serde(default)]
    pub words: Vec<ProjectWord>,
}

/// Una palabra con su tiempo de inicio. El fin lo calcula `Project::normalize`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProjectWord {
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub start_ms: u64,
    #[serde(default)]
    pub end_ms: u64,
}

impl Project {
    /// Ordena los tiempos del proyecto:
    ///
    /// - Suma `offset_ms` a todos los tiempos y los limita a 0 o más.
    /// - Deja `offset_ms` en 0 (ya aplicado).
    /// - Garantiza que el fin de cada frase no sea anterior al inicio.
    /// - Calcula el fin de cada palabra: inicio de la palabra siguiente,
    ///   o fin de la frase para la última. Las palabras se limitan al rango
    ///   de su frase.
    /// - Recorta los textos.
    pub fn normalize(&mut self) {
        if self.version == 0 {
            self.version = 2;
        }
        let offset = self.offset_ms.clamp(-600_000, 600_000);
        let shift = |v: u64| -> u64 { (v as i64 + offset).max(0) as u64 };

        for cue in &mut self.cues {
            cue.text = cue.text.trim().to_string();
            cue.translation = cue.translation.trim().to_string();

            let Some(raw_start) = cue.start_ms else {
                cue.end_ms = None;
                cue.words.clear();
                continue;
            };
            let start = shift(raw_start);
            let end = shift(cue.end_ms.unwrap_or(raw_start)).max(start);
            cue.start_ms = Some(start);
            cue.end_ms = Some(end);

            let n = cue.words.len();
            for k in 0..n {
                let ws = shift(cue.words[k].start_ms).clamp(start, end);
                cue.words[k].start_ms = ws;
                cue.words[k].text = cue.words[k].text.trim().to_string();
            }
            for k in 0..n {
                let ws = cue.words[k].start_ms;
                let raw_end = if k + 1 < n {
                    cue.words[k + 1].start_ms
                } else {
                    end
                };
                cue.words[k].end_ms = raw_end.clamp(start, end).max(ws);
            }
        }

        self.offset_ms = 0;
        if self.duration_ms == 0 {
            self.duration_ms = self
                .cues
                .iter()
                .filter_map(|c| c.end_ms)
                .max()
                .unwrap_or(0);
        }
    }

    /// Lee un proyecto desde JSON.
    pub fn from_json(text: &str) -> Result<Project, String> {
        let text = text.trim_start_matches('\u{feff}');
        serde_json::from_str::<Project>(text).map_err(|e| format!("JSON no válido: {e}"))
    }

    /// Escribe el proyecto como JSON legible.
    pub fn to_json(&self) -> Result<String, String> {
        serde_json::to_string_pretty(self).map_err(|e| e.to_string())
    }
}

/// Frases del proyecto que tienen marca de inicio, con su rango ya corregido.
fn timed_cues(project: &Project) -> Vec<(u64, u64, &ProjectCue)> {
    project
        .cues
        .iter()
        .filter_map(|cue| {
            let start = cue.start_ms?;
            let end = cue.end_ms.unwrap_or(start).max(start);
            Some((start, end, cue))
        })
        .collect()
}

/// Formatea milisegundos como tiempo VTT: `HH:MM:SS.mmm`.
pub fn vtt_time(ms: u64) -> String {
    srt_time(ms).replace(',', ".")
}

fn ass_escape(text: &str) -> String {
    text.replace("\r\n", "\n")
        .replace('\n', "\\N")
        .replace('{', "\\{")
        .replace('}', "\\}")
}

fn ass_header(title: &str, style: &str) -> String {
    let title = if title.trim().is_empty() {
        "LetraSync"
    } else {
        title.trim()
    };
    format!(
        "[Script Info]
Title: {title}
ScriptType: v4.00+
WrapStyle: 2
ScaledBorderAndShadow: yes
PlayResX: 1920
PlayResY: 1080

[V4+ Styles]
Format: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding
{style}

[Events]
Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text
"
    )
}

const STYLE_DEFAULT: &str =
    "Style: Default,Arial,64,&H00FFFFFF,&H000000FF,&H00000000,&H80000000,0,0,0,0,100,100,0,0,1,3,1,2,60,60,60,1";
/// Estilo karaoke: la parte cantada se pinta en ámbar y la que falta en blanco.
const STYLE_KARAOKE: &str =
    "Style: Karaoke,Arial,64,&H0000E5FF,&H00FFFFFF,&H00000000,&H80000000,0,0,0,0,100,100,0,0,1,3,1,2,60,60,60,1";

/// Líneas de texto de un cue para SRT/VTT: la frase y, si existe, la traducción.
fn plain_lines(cue: &ProjectCue) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for raw in [cue.text.as_str(), cue.translation.as_str()] {
        let clean = raw.replace("\r\n", "\n");
        for line in clean.lines() {
            let line = line.trim();
            if !line.is_empty() {
                lines.push(line.to_string());
            }
        }
    }
    lines
}

/// Texto de un cue para SRT/VTT: frase y traducción en líneas separadas.
pub fn cue_plain_text(cue: &ProjectCue) -> String {
    plain_lines(cue).join("\n")
}

/// Genera el SRT de un proyecto: frase y traducción (si existe) en dos líneas.
pub fn render_srt(project: &Project) -> String {
    let mut out = String::new();
    for (i, (start, end, cue)) in timed_cues(project).into_iter().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        out.push_str(&format!(
            "{}\n{} --> {}\n{}\n",
            i + 1,
            srt_time(start),
            srt_time(end),
            cue_plain_text(cue)
        ));
    }
    out
}

/// Genera el VTT de un proyecto.
pub fn render_vtt(project: &Project) -> String {
    let mut out = String::from("WEBVTT\n\n");
    for (i, (start, end, cue)) in timed_cues(project).into_iter().enumerate() {
        let text = cue_plain_text(cue).replace("-->", "--&gt;");
        out.push_str(&format!(
            "{}\n{} --> {}\n{}\n\n",
            i + 1,
            vtt_time(start),
            vtt_time(end),
            text
        ));
    }
    out
}

/// Genera el ASS de un proyecto (estilo `Default`, frase y traducción en dos líneas).
pub fn render_ass(project: &Project) -> String {
    let mut out = ass_header(&project.title, STYLE_DEFAULT);
    for (start, end, cue) in timed_cues(project) {
        let mut text = ass_escape(&cue.text);
        if !cue.translation.trim().is_empty() {
            text.push_str("\\N");
            text.push_str(&ass_escape(&cue.translation));
        }
        out.push_str(&format!(
            "Dialogue: 0,{},{},Default,,0,0,0,,{}\n",
            ass_time(start),
            ass_time(end),
            text
        ));
    }
    out
}

/// Reparte la duración de una frase entre sus palabras según su longitud.
///
/// Se usa cuando una frase no tiene marcas por palabra.
pub fn estimate_words(text: &str, start_ms: u64, end_ms: u64) -> Vec<ProjectWord> {
    let parts: Vec<&str> = text.split_whitespace().collect();
    if parts.is_empty() {
        return Vec::new();
    }
    let end_ms = end_ms.max(start_ms);
    let weights: Vec<u64> = parts.iter().map(|p| p.chars().count().max(1) as u64).collect();
    let total: u64 = weights.iter().sum();
    let duration = end_ms - start_ms;

    let mut out = Vec::with_capacity(parts.len());
    let mut acc = 0u64;
    for (i, part) in parts.iter().enumerate() {
        let w_start = start_ms + duration * acc / total;
        acc += weights[i];
        let w_end = if i + 1 == parts.len() {
            end_ms
        } else {
            start_ms + duration * acc / total
        };
        out.push(ProjectWord {
            text: part.to_string(),
            start_ms: w_start,
            end_ms: w_end.max(w_start),
        });
    }
    out
}

/// Texto de un cue para ASS karaoke: `{\kf<cs>}palabra` por palabra y, si
/// existe, la traducción después de `\N` sin karaoke.
fn karaoke_text(cue: &ProjectCue, start_ms: u64, end_ms: u64) -> String {
    let words: Vec<ProjectWord> = if cue.words.is_empty() {
        estimate_words(&cue.text, start_ms, end_ms)
    } else {
        cue.words
            .iter()
            .cloned()
            .map(|mut w| {
                w.start_ms = w.start_ms.clamp(start_ms, end_ms);
                w.end_ms = w.end_ms.clamp(start_ms, end_ms).max(w.start_ms);
                w.text = w.text.trim().to_string();
                w
            })
            .collect()
    };

    let mut out = String::new();
    if words.is_empty() {
        out.push_str(&ass_escape(&cue.text));
    } else {
        let total_cs = (end_ms / 10).saturating_sub(start_ms / 10);
        let n = words.len();
        let mut cs: Vec<u64> = words
            .iter()
            .map(|w| ((w.end_ms.saturating_sub(w.start_ms) as f64) / 10.0).round() as u64)
            .collect();

        // La suma de las duraciones debe ser la duración de la frase en centésimas.
        let sum: u64 = cs.iter().sum();
        if sum > total_cs {
            let mut excess = sum - total_cs;
            for v in cs.iter_mut().rev() {
                let take = (*v).min(excess);
                *v -= take;
                excess -= take;
                if excess == 0 {
                    break;
                }
            }
        } else if sum < total_cs {
            if let Some(last) = cs.last_mut() {
                *last += total_cs - sum;
            }
        }

        for (i, word) in words.iter().enumerate() {
            out.push_str(&format!("{{\\kf{}}}{}", cs[i], ass_escape(&word.text)));
            if i + 1 < n {
                out.push(' ');
            }
        }
    }

    let translation = cue.translation.trim();
    if !translation.is_empty() {
        if !out.is_empty() {
            out.push_str("\\N");
        }
        out.push_str(&ass_escape(translation));
    }
    out
}

/// Genera el ASS karaoke: cada palabra se ilumina con `\kf` según su tiempo.
pub fn render_ass_karaoke(project: &Project) -> String {
    let mut out = ass_header(&project.title, STYLE_KARAOKE);
    for (start, end, cue) in timed_cues(project) {
        out.push_str(&format!(
            "Dialogue: 0,{},{},Karaoke,,0,0,0,,{}\n",
            ass_time(start),
            ass_time(end),
            karaoke_text(cue, start, end)
        ));
    }
    out
}

/// Genera el JSON del proyecto ya normalizado (con el desplazamiento aplicado).
pub fn render_json(project: &Project) -> Result<String, String> {
    let mut out = project.to_json()?;
    out.push('\n');
    Ok(out)
}

// ---------------------------------------------------------------------------
// Importar SRT
// ---------------------------------------------------------------------------

fn parse_timestamp(raw: &str) -> Result<u64, String> {
    let s = raw.trim();
    let (hms, frac) = s
        .rsplit_once([',', '.'])
        .ok_or_else(|| format!("Tiempo no válido: «{s}»"))?;
    if frac.is_empty() || frac.len() > 3 || !frac.chars().all(|c| c.is_ascii_digit()) {
        return Err(format!("Tiempo no válido: «{s}»"));
    }
    let millis = frac
        .parse::<u64>()
        .map_err(|_| format!("Tiempo no válido: «{s}»"))?
        * 10u64.pow(3 - frac.len() as u32);

    let parts: Vec<&str> = hms.split(':').collect();
    if parts.len() != 2 && parts.len() != 3 {
        return Err(format!("Tiempo no válido: «{s}»"));
    }
    let mut nums = Vec::with_capacity(parts.len());
    for part in &parts {
        nums.push(
            part.trim()
                .parse::<u64>()
                .map_err(|_| format!("Tiempo no válido: «{s}»"))?,
        );
    }
    let (hours, minutes, seconds) = if nums.len() == 3 {
        (nums[0], nums[1], nums[2])
    } else {
        (0, nums[0], nums[1])
    };
    if minutes >= 60 || seconds >= 60 {
        return Err(format!("Tiempo no válido: «{s}»"));
    }
    Ok(((hours * 60 + minutes) * 60 + seconds) * 1000 + millis)
}

fn parse_srt_timing(line: &str) -> Result<(u64, u64), String> {
    let (left, right) = line
        .split_once("-->")
        .ok_or_else(|| format!("Falta la flecha --> en «{}»", line.trim()))?;
    let end_token = right
        .split_whitespace()
        .next()
        .ok_or_else(|| format!("Falta el tiempo final en «{}»", line.trim()))?;
    Ok((parse_timestamp(left)?, parse_timestamp(end_token)?))
}

/// Quita etiquetas tipo `<i>`, `<b>`, `<font ...>` del texto de un SRT.
fn strip_tags(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_tag = false;
    for ch in text.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out
}

/// Lee un SRT y lo convierte en proyecto.
///
/// Acepta BOM, saltos CRLF, índice numérico opcional, milisegundos con coma o
/// punto, y etiquetas HTML sencillas. Si un bloque tiene más de una línea de
/// texto, la primera es la frase y el resto la traducción.
pub fn parse_srt(input: &str) -> Result<Project, String> {
    let text = input
        .trim_start_matches('\u{feff}')
        .replace("\r\n", "\n")
        .replace('\r', "\n");

    let mut cues: Vec<ProjectCue> = Vec::new();
    for (block_index, raw_block) in text.split("\n\n").enumerate() {
        let block = raw_block.trim_matches('\n');
        if block.trim().is_empty() {
            continue;
        }
        let lines: Vec<&str> = block.lines().collect();
        let timing_index = if lines[0].contains("-->") { 0 } else { 1 };
        if lines.len() <= timing_index {
            return Err(format!("Bloque {}: no tiene línea de tiempos", block_index + 1));
        }
        let (start, end) = parse_srt_timing(lines[timing_index])
            .map_err(|e| format!("Bloque {}: {e}", block_index + 1))?;

        let text_lines: Vec<String> = lines[timing_index + 1..]
            .iter()
            .map(|l| strip_tags(l).trim().to_string())
            .filter(|l| !l.is_empty())
            .collect();
        if text_lines.is_empty() {
            return Err(format!("Bloque {}: no tiene texto", block_index + 1));
        }

        cues.push(ProjectCue {
            text: text_lines[0].clone(),
            translation: text_lines[1..].join(" "),
            start_ms: Some(start),
            end_ms: Some(end.max(start)),
            words: Vec::new(),
        });
    }

    if cues.is_empty() {
        return Err("El archivo SRT no tiene bloques válidos".into());
    }

    let duration_ms = cues.iter().filter_map(|c| c.end_ms).max().unwrap_or(0);
    Ok(Project {
        version: 2,
        title: String::new(),
        mode: String::new(),
        duration_ms,
        offset_ms: 0,
        cues,
    })
}

// ---------------------------------------------------------------------------
// Servidor
// ---------------------------------------------------------------------------

async fn index() -> Html<&'static str> {
    Html(INDEX_HTML)
}

fn text_response(body: String) -> Response {
    (
        [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        body,
    )
        .into_response()
}

fn json_response(project: &Project) -> Response {
    match render_json(project) {
        Ok(body) => (
            [(header::CONTENT_TYPE, "application/json; charset=utf-8")],
            body,
        )
            .into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e).into_response(),
    }
}

fn export_with(body: &str, render: fn(&Project) -> String) -> Response {
    match Project::from_json(body) {
        Ok(mut project) => {
            project.normalize();
            text_response(render(&project))
        }
        Err(e) => (StatusCode::BAD_REQUEST, e).into_response(),
    }
}

async fn api_export_srt(body: String) -> Response {
    export_with(&body, render_srt)
}
async fn api_export_ass(body: String) -> Response {
    export_with(&body, render_ass)
}
async fn api_export_vtt(body: String) -> Response {
    export_with(&body, render_vtt)
}
async fn api_export_ass_karaoke(body: String) -> Response {
    export_with(&body, render_ass_karaoke)
}

async fn api_export_json(body: String) -> Response {
    match Project::from_json(&body) {
        Ok(mut project) => {
            project.normalize();
            json_response(&project)
        }
        Err(e) => (StatusCode::BAD_REQUEST, e).into_response(),
    }
}

async fn api_import_srt(body: String) -> Response {
    match parse_srt(&body) {
        Ok(project) => json_response(&project),
        Err(e) => (StatusCode::BAD_REQUEST, e).into_response(),
    }
}

async fn api_import_json(body: String) -> Response {
    match Project::from_json(&body) {
        Ok(mut project) => {
            project.normalize();
            json_response(&project)
        }
        Err(e) => (StatusCode::BAD_REQUEST, e).into_response(),
    }
}

/// Construye el router de la app: la página y la API local de exportación.
pub fn app() -> Router {
    Router::new()
        .route("/", get(index))
        .route("/api/export/srt", post(api_export_srt))
        .route("/api/export/ass", post(api_export_ass))
        .route("/api/export/vtt", post(api_export_vtt))
        .route("/api/export/ass-karaoke", post(api_export_ass_karaoke))
        .route("/api/export/json", post(api_export_json))
        .route("/api/import/srt", post(api_import_srt))
        .route("/api/import/json", post(api_import_json))
}
