use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use tower::ServiceExt;

const PROJECT_JSON: &str = r#"{
  "version": 2,
  "title": "Demo",
  "mode": "phrase",
  "duration_ms": 6000,
  "offset_ms": 0,
  "cues": [
    { "text": "Primera frase", "translation": "الترجمة", "start_ms": 1250, "end_ms": 3500, "words": [] },
    { "text": "Segunda frase", "translation": "", "start_ms": 3500, "end_ms": 6000, "words": [] }
  ]
}"#;

async fn post(path: &str, body: &str) -> (StatusCode, String) {
    let request = Request::builder()
        .method("POST")
        .uri(path)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    let response = letrasync::app().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

#[tokio::test]
async fn index_serves_the_page() {
    let request = Request::builder().uri("/").body(Body::empty()).unwrap();
    let response = letrasync::app().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let html = String::from_utf8(bytes.to_vec()).unwrap();
    assert!(html.contains("<title>LetraSync</title>"));
}

#[tokio::test]
async fn export_srt_endpoint() {
    let (status, body) = post("/api/export/srt", PROJECT_JSON).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("1\n00:00:01,250 --> 00:00:03,500\nPrimera frase\nالترجمة\n"));
    assert!(body.contains("2\n00:00:03,500 --> 00:00:06,000\nSegunda frase\n"));
}

#[tokio::test]
async fn export_ass_and_karaoke_endpoints() {
    let (status, body) = post("/api/export/ass", PROJECT_JSON).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("Title: Demo"));
    assert!(body.contains("Dialogue: 0,0:00:01.25,0:00:03.50,Default,,0,0,0,,Primera frase\\Nالترجمة\n"));

    let (status, body) = post("/api/export/ass-karaoke", PROJECT_JSON).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("Style: Karaoke,Arial,64,"));
    assert!(body.contains("{\\kf") && body.contains(",Karaoke,,0,0,0,,"));
}

#[tokio::test]
async fn export_vtt_endpoint() {
    let (status, body) = post("/api/export/vtt", PROJECT_JSON).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.starts_with("WEBVTT\n\n1\n00:00:01.250 --> 00:00:03.500\nPrimera frase\nالترجمة\n"));
}

#[tokio::test]
async fn export_json_applies_offset_and_returns_valid_json() {
    let with_offset = PROJECT_JSON.replace("\"offset_ms\": 0", "\"offset_ms\": 100");
    let (status, body) = post("/api/export/json", &with_offset).await;
    assert_eq!(status, StatusCode::OK);
    let p = letrasync::Project::from_json(&body).unwrap();
    assert_eq!(p.offset_ms, 0);
    assert_eq!(p.cues[0].start_ms, Some(1350));
    assert_eq!(p.cues[1].start_ms, Some(3600));
}

#[tokio::test]
async fn bad_json_returns_400_with_message() {
    let (status, body) = post("/api/export/srt", "{ roto").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body.contains("JSON no válido"));
}

#[tokio::test]
async fn import_srt_endpoint_returns_project() {
    let srt = "1\n00:00:01,000 --> 00:00:02,500\nHola\n\n2\n00:00:02,500 --> 00:00:04,000\nMundo\n";
    let (status, body) = post("/api/import/srt", srt).await;
    assert_eq!(status, StatusCode::OK);
    let p = letrasync::Project::from_json(&body).unwrap();
    assert_eq!(p.cues.len(), 2);
    assert_eq!(p.cues[0].text, "Hola");
    assert_eq!(p.cues[0].start_ms, Some(1000));
    assert_eq!(p.duration_ms, 4000);
}

#[tokio::test]
async fn import_srt_and_json_reject_invalid_input() {
    let (status, body) = post("/api/import/srt", "no es un srt").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body.contains("Bloque 1"));

    let (status, body) = post("/api/import/json", "[1,2,3]").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body.contains("JSON no válido"));
}

#[tokio::test]
async fn import_json_endpoint_normalizes() {
    let (status, body) = post("/api/import/json", PROJECT_JSON).await;
    assert_eq!(status, StatusCode::OK);
    let p = letrasync::Project::from_json(&body).unwrap();
    assert_eq!(p.title, "Demo");
    assert_eq!(p.cues[1].end_ms, Some(6000));
}
