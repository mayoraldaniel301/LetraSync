use letrasync::{
    estimate_words, parse_srt, render_ass, render_ass_karaoke, render_json, render_srt, render_vtt,
    vtt_time, Project, ProjectCue, ProjectWord,
};

fn word(text: &str, start_ms: u64) -> ProjectWord {
    ProjectWord {
        text: text.into(),
        start_ms,
        end_ms: 0,
    }
}

fn cue(
    text: &str,
    translation: &str,
    start_ms: Option<u64>,
    end_ms: Option<u64>,
    words: Vec<ProjectWord>,
) -> ProjectCue {
    ProjectCue {
        text: text.into(),
        translation: translation.into(),
        start_ms,
        end_ms,
        words,
    }
}

fn sample_project() -> Project {
    Project {
        version: 2,
        title: "Mi canción".into(),
        mode: "phrase".into(),
        duration_ms: 6000,
        offset_ms: 0,
        cues: vec![
            cue("Primera frase", "الترجمة الأولى", Some(1250), Some(3500), vec![]),
            cue("Segunda frase", "", Some(3500), Some(6000), vec![]),
        ],
    }
}

// ---------- VTT ----------

#[test]
fn vtt_time_uses_dot_for_millis() {
    assert_eq!(vtt_time(0), "00:00:00.000");
    assert_eq!(vtt_time(1250), "00:00:01.250");
    assert_eq!(vtt_time(3_723_456), "01:02:03.456");
}

#[test]
fn render_vtt_writes_header_and_bilingual_blocks() {
    let vtt = render_vtt(&sample_project());
    let expected = "\
WEBVTT

1
00:00:01.250 --> 00:00:03.500
Primera frase
الترجمة الأولى

2
00:00:03.500 --> 00:00:06.000
Segunda frase

";
    assert_eq!(vtt, expected);
}

#[test]
fn render_vtt_without_cues_is_only_the_header() {
    let mut p = sample_project();
    p.cues.clear();
    assert_eq!(render_vtt(&p), "WEBVTT\n\n");
}

// ---------- SRT / ASS de proyecto ----------

#[test]
fn render_srt_adds_translation_as_second_line_and_skips_unmarked() {
    let mut p = sample_project();
    p.cues.push(cue("Sin marcar", "x", None, None, vec![]));
    let srt = render_srt(&p);
    assert!(srt.contains("1\n00:00:01,250 --> 00:00:03,500\nPrimera frase\nالترجمة الأولى\n"));
    assert!(srt.contains("2\n00:00:03,500 --> 00:00:06,000\nSegunda frase\n"));
    assert!(!srt.contains("Sin marcar"));
    assert_eq!(srt.matches("-->").count(), 2);
}

#[test]
fn render_ass_uses_project_title_and_translation_line() {
    let ass = render_ass(&sample_project());
    assert!(ass.contains("Title: Mi canción\n"));
    assert!(ass.contains("Style: Default,Arial,64,"));
    assert!(ass.contains(
        "Dialogue: 0,0:00:01.25,0:00:03.50,Default,,0,0,0,,Primera frase\\Nالترجمة الأولى\n"
    ));
    assert!(ass.contains("Dialogue: 0,0:00:03.50,0:00:06.00,Default,,0,0,0,,Segunda frase\n"));
}

#[test]
fn render_ass_without_title_uses_letrasync() {
    let mut p = sample_project();
    p.title = "   ".into();
    assert!(render_ass(&p).contains("Title: LetraSync\n"));
}

// ---------- normalización ----------

#[test]
fn normalize_applies_global_offset_and_clamps_at_zero() {
    let mut p = sample_project();
    p.offset_ms = -1500;
    p.normalize();
    assert_eq!(p.offset_ms, 0);
    assert_eq!(p.cues[0].start_ms, Some(0));
    assert_eq!(p.cues[0].end_ms, Some(2000));
    assert_eq!(p.cues[1].start_ms, Some(2000));
    assert_eq!(p.cues[1].end_ms, Some(4500));
}

#[test]
fn normalize_applies_positive_offset_to_words_too() {
    let mut p = sample_project();
    p.offset_ms = 250;
    p.cues[0].words = vec![word("Primera", 1250), word("frase", 2000)];
    p.normalize();
    assert_eq!(p.cues[0].words[0].start_ms, 1500);
    assert_eq!(p.cues[0].words[0].end_ms, 2250);
    assert_eq!(p.cues[0].words[1].start_ms, 2250);
    assert_eq!(p.cues[0].words[1].end_ms, 3750);
}

#[test]
fn normalize_derives_word_ends_and_clamps_to_cue() {
    let mut p = sample_project();
    p.cues[0].words = vec![word("Primera", 1000), word("frase", 2200), word("extra", 9000)];
    p.normalize();
    let words = &p.cues[0].words;
    assert_eq!((words[0].start_ms, words[0].end_ms), (1250, 2200));
    assert_eq!((words[1].start_ms, words[1].end_ms), (2200, 3500));
    // La palabra que cae fuera de la frase se limita al fin de la frase.
    assert_eq!((words[2].start_ms, words[2].end_ms), (3500, 3500));
}

#[test]
fn normalize_keeps_end_after_start_and_drops_words_of_unmarked_cues() {
    let mut p = sample_project();
    p.cues[0].end_ms = Some(100);
    p.cues[1].start_ms = None;
    p.cues[1].end_ms = Some(9000);
    p.cues[1].words = vec![word("Segunda", 3500)];
    p.normalize();
    assert_eq!(p.cues[0].end_ms, Some(1250));
    assert_eq!(p.cues[1].end_ms, None);
    assert!(p.cues[1].words.is_empty());
}

#[test]
fn normalize_sets_duration_from_last_end_when_missing() {
    let mut p = sample_project();
    p.duration_ms = 0;
    p.normalize();
    assert_eq!(p.duration_ms, 6000);
}

// ---------- JSON ----------

#[test]
fn project_json_round_trip() {
    let p = sample_project();
    let json = p.to_json().unwrap();
    let back = Project::from_json(&json).unwrap();
    assert_eq!(back, p);
}

#[test]
fn project_from_json_rejects_invalid_input() {
    assert!(Project::from_json("{ no es json").is_err());
    assert!(Project::from_json("{\"cues\": \"no es una lista\"}").is_err());
}

#[test]
fn project_from_json_accepts_minimal_object() {
    let p = Project::from_json("{}").unwrap();
    assert_eq!(p.version, 2);
    assert!(p.cues.is_empty());
    assert_eq!(p.offset_ms, 0);
}

#[test]
fn render_json_normalizes_and_ends_with_newline() {
    let mut p = sample_project();
    p.offset_ms = 100;
    p.normalize();
    let json = render_json(&p).unwrap();
    assert!(json.ends_with('\n'));
    let back = Project::from_json(&json).unwrap();
    assert_eq!(back.cues[0].start_ms, Some(1350));
    assert_eq!(back.offset_ms, 0);
}

// ---------- palabras y karaoke ----------

#[test]
fn estimate_words_splits_duration_by_length() {
    let words = estimate_words("uno dos tres", 1000, 7000);
    assert_eq!(words.len(), 3);
    assert_eq!(words[0].start_ms, 1000);
    // "uno" y "dos" miden 3 y "tres" mide 4: 6 s entre 10 partes.
    assert_eq!(words[0].end_ms, 2800);
    assert_eq!(words[1].start_ms, 2800);
    assert_eq!(words[1].end_ms, 4600);
    assert_eq!(words[2].start_ms, 4600);
    assert_eq!(words[2].end_ms, 7000);
}

#[test]
fn estimate_words_handles_empty_text_and_zero_duration() {
    assert!(estimate_words("   ", 0, 1000).is_empty());
    let words = estimate_words("hola", 500, 500);
    assert_eq!((words[0].start_ms, words[0].end_ms), (500, 500));
}

#[test]
fn karaoke_ass_uses_word_marks_when_present() {
    let mut p = sample_project();
    p.cues[0].words = vec![word("Primera", 1250), word("frase", 2000)];
    p.normalize();

    let ass = render_ass_karaoke(&p);
    assert!(ass.contains("Style: Karaoke,Arial,64,"));
    // 1250 -> 2000 = 75 cs; 2000 -> 3500 = 150 cs.
    assert!(ass.contains(
        "Dialogue: 0,0:00:01.25,0:00:03.50,Karaoke,,0,0,0,,{\\kf75}Primera {\\kf150}frase\\Nالترجمة الأولى\n"
    ));
}

#[test]
fn karaoke_ass_estimates_words_when_phrase_has_none() {
    let ass = render_ass_karaoke(&sample_project());
    // "Segunda frase" (7 + 5 = 12 partes) entre 3500 y 6000: 2500 ms.
    assert!(ass.contains(
        "Dialogue: 0,0:00:03.50,0:00:06.00,Karaoke,,0,0,0,,{\\kf146}Segunda {\\kf104}frase\n"
    ));
}

#[test]
fn karaoke_ass_word_durations_match_cue_duration_in_centiseconds() {
    let mut p = Project {
        version: 2,
        title: "T".into(),
        mode: "word".into(),
        duration_ms: 3000,
        offset_ms: 0,
        cues: vec![cue(
            "a bb ccc",
            "",
            Some(1000),
            Some(3000),
            vec![word("a", 1000), word("bb", 1333), word("ccc", 2111)],
        )],
    };
    p.normalize();
    let ass = render_ass_karaoke(&p);
    let line = ass.lines().find(|l| l.starts_with("Dialogue: ")).unwrap();
    let total_cs = (3000u64 / 10) - (1000u64 / 10);
    let sum: u64 = line
        .split("\\kf")
        .skip(1)
        .map(|part| {
            part.chars()
                .take_while(|c| c.is_ascii_digit())
                .collect::<String>()
                .parse::<u64>()
                .unwrap()
        })
        .sum();
    assert_eq!(sum, total_cs);
    assert!(line.contains("{\\kf33}a {\\kf78}bb {\\kf89}ccc"));
}

#[test]
fn karaoke_ass_handles_empty_text() {
    let mut p = sample_project();
    p.cues[0].text = String::new();
    let ass = render_ass_karaoke(&p);
    assert!(ass.contains("Dialogue: 0,0:00:01.25,0:00:03.50,Karaoke,,0,0,0,,الترجمة الأولى\n"));
}

// ---------- importar SRT ----------

#[test]
fn parse_srt_reads_cues_and_second_line_as_translation() {
    let srt = "1\r\n00:00:01,250 --> 00:00:03,500\r\nPrimera frase\r\nالترجمة الأولى\r\n\r\n2\r\n00:00:03,500 --> 00:00:06,000\r\nSegunda frase\r\n";
    let p = parse_srt(&format!("\u{feff}{srt}")).unwrap();
    assert_eq!(p.cues.len(), 2);
    assert_eq!(p.cues[0].text, "Primera frase");
    assert_eq!(p.cues[0].translation, "الترجمة الأولى");
    assert_eq!((p.cues[0].start_ms, p.cues[0].end_ms), (Some(1250), Some(3500)));
    assert_eq!(p.cues[1].translation, "");
    assert_eq!((p.cues[1].start_ms, p.cues[1].end_ms), (Some(3500), Some(6000)));
    assert_eq!(p.duration_ms, 6000);
    assert_eq!(p.version, 2);
}

#[test]
fn parse_srt_accepts_optional_index_dot_millis_and_extra_settings() {
    let srt = "00:00:01.5 --> 00:00:02.250 X1:40 X2:600\nHola\n\n9\n0:00:03,000 --> 0:00:04,000\n<i>Mundo</i>\n";
    let p = parse_srt(srt).unwrap();
    assert_eq!(p.cues.len(), 2);
    assert_eq!((p.cues[0].start_ms, p.cues[0].end_ms), (Some(1500), Some(2250)));
    assert_eq!(p.cues[1].text, "Mundo");
    assert_eq!(p.cues[1].start_ms, Some(3000));
}

#[test]
fn parse_srt_errors_are_clear() {
    assert!(parse_srt("").is_err());
    assert!(parse_srt("1\nsin tiempos\nHola\n").unwrap_err().contains("Bloque 1"));
    let err = parse_srt("1\n00:00:01,000 --> 00:00:02,000\n\n").unwrap_err();
    assert!(err.contains("Bloque 1"));
    assert!(parse_srt("1\n00:00:xx,000 --> 00:00:02,000\nHola\n").is_err());
}

#[test]
fn parse_srt_then_render_srt_keeps_times_and_lines() {
    let srt = "1\n00:00:01,250 --> 00:00:03,500\nPrimera\nالترجمة\n\n2\n00:00:03,500 --> 00:00:06,000\nSegunda\n";
    let p = parse_srt(srt).unwrap();
    assert_eq!(render_srt(&p), srt);
}
