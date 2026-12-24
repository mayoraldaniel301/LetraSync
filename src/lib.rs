//! Lógica de LetraSync: construcción de cues y exportación a SRT y ASS.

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
        let text = cue
            .text
            .replace("\r\n", "\n")
            .replace('\n', "\\N");
        out.push_str(&format!(
            "Dialogue: 0,{},{},Default,,0,0,0,,{}\n",
            ass_time(cue.start_ms),
            ass_time(cue.end_ms),
            text
        ));
    }
    out
}
