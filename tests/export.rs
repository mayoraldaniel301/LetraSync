use letrasync::{ass_time, build_cues, srt_time, to_ass, to_srt, Cue};

fn phrases(lines: &[&str]) -> Vec<String> {
    lines.iter().map(|s| s.to_string()).collect()
}

#[test]
fn srt_time_formats_hours_minutes_seconds_and_millis() {
    assert_eq!(srt_time(0), "00:00:00,000");
    assert_eq!(srt_time(1250), "00:00:01,250");
    assert_eq!(srt_time(3_723_456), "01:02:03,456");
    assert_eq!(srt_time(36_000_000), "10:00:00,000");
}

#[test]
fn ass_time_formats_centiseconds() {
    assert_eq!(ass_time(0), "0:00:00.00");
    assert_eq!(ass_time(1250), "0:00:01.25");
    assert_eq!(ass_time(3456), "0:00:03.45");
    assert_eq!(ass_time(90_050), "0:01:30.05");
    assert_eq!(ass_time(3_723_456), "1:02:03.45");
}

#[test]
fn build_cues_uses_next_mark_as_end_and_audio_end_for_last() {
    let cues = build_cues(&phrases(&["Uno", "Dos", "Tres"]), &[1000, 2500, 4000], 9000);
    assert_eq!(
        cues,
        vec![
            Cue { start_ms: 1000, end_ms: 2500, text: "Uno".into() },
            Cue { start_ms: 2500, end_ms: 4000, text: "Dos".into() },
            Cue { start_ms: 4000, end_ms: 9000, text: "Tres".into() },
        ]
    );
}

#[test]
fn build_cues_trims_text_and_ignores_unmarked_phrases() {
    let cues = build_cues(&phrases(&["  Hola  ", "Mundo", "Sin marca"]), &[500, 1500], 3000);
    assert_eq!(cues.len(), 2);
    assert_eq!(cues[0].text, "Hola");
    assert_eq!(cues[1].text, "Mundo");
}

#[test]
fn build_cues_end_is_never_before_start() {
    let cues = build_cues(&phrases(&["A", "B"]), &[2000, 2000], 1500);
    assert_eq!(cues[0].end_ms, 2000);
    assert_eq!(cues[1].end_ms, 2000);
}

#[test]
fn build_cues_without_marks_returns_empty() {
    assert!(build_cues(&phrases(&["Uno"]), &[], 5000).is_empty());
    assert!(build_cues(&[], &[100], 5000).is_empty());
}

#[test]
fn to_srt_writes_numbered_blocks() {
    let cues = build_cues(&phrases(&["Primera", "Segunda"]), &[1250, 3500], 6000);
    let expected = "\
1
00:00:01,250 --> 00:00:03,500
Primera

2
00:00:03,500 --> 00:00:06,000
Segunda
";
    assert_eq!(to_srt(&cues), expected);
}

#[test]
fn to_srt_handles_empty_input() {
    assert_eq!(to_srt(&[]), "");
}

#[test]
fn to_ass_writes_header_styles_and_dialogues() {
    let cues = build_cues(&phrases(&["Primera frase", "Segunda frase"]), &[1250, 3500], 6000);
    let ass = to_ass(&cues);

    assert!(ass.contains("[Script Info]"));
    assert!(ass.contains("ScriptType: v4.00+"));
    assert!(ass.contains("[V4+ Styles]"));
    assert!(ass.contains("Style: Default,Arial,"));
    assert!(ass.contains(
        "Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\n"
    ));
    assert!(ass.contains(
        "Dialogue: 0,0:00:01.25,0:00:03.50,Default,,0,0,0,,Primera frase\n"
    ));
    assert!(ass.contains(
        "Dialogue: 0,0:00:03.50,0:00:06.00,Default,,0,0,0,,Segunda frase\n"
    ));
}

#[test]
fn to_ass_ends_with_newline_and_has_one_dialogue_per_cue() {
    let cues = build_cues(&phrases(&["A", "B", "C"]), &[0, 1000, 2000], 3000);
    let ass = to_ass(&cues);
    assert!(ass.ends_with('\n'));
    assert_eq!(ass.matches("Dialogue: ").count(), 3);
}

#[test]
fn to_ass_escapes_line_breaks_in_text() {
    let cues = vec![Cue { start_ms: 0, end_ms: 1000, text: "Linea uno\nLinea dos".into() }];
    let ass = to_ass(&cues);
    assert!(ass.contains(",,Linea uno\\NLinea dos\n"));
}

#[test]
fn to_ass_handles_empty_input() {
    assert_eq!(to_ass(&[]), "");
}
