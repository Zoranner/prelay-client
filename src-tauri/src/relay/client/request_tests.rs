use std::{
    fs,
    io::{Read, Write},
    net::TcpListener,
    sync::{Arc, Mutex},
    thread,
};

use tempfile::tempdir;

use crate::identity::credentials::{CredentialRecord, CredentialStore};

use super::{download_percent, ApiClient};

struct StaticCredentials;

impl CredentialStore for StaticCredentials {
    fn load(&self) -> Result<Option<CredentialRecord>, String> {
        Ok(Some(CredentialRecord {
            current: "credential".to_string(),
            pending: None,
        }))
    }

    fn save_initial(&self, _credential: &str) -> Result<CredentialRecord, String> {
        Err("not used".to_string())
    }

    fn begin_rotation(&self, _credential: &str) -> Result<(), String> {
        Err("not used".to_string())
    }

    fn complete_rotation(&self, _expected_credential: &str) -> Result<(), String> {
        Err("not used".to_string())
    }

    fn confirm_pending(&self) -> Result<(), String> {
        Ok(())
    }

    fn discard_pending(&self) -> Result<(), String> {
        Ok(())
    }

    fn delete(&self) -> Result<(), String> {
        Err("not used".to_string())
    }
}

struct ProgressSink(Arc<Mutex<Vec<u8>>>);

impl ProgressSink {
    fn record(&self, value: u8) {
        self.0.lock().expect("lock progress").push(value);
    }
}

#[test]
fn calculates_download_percentages_without_exceeding_bounds() {
    assert_eq!(download_percent(0, Some(100)), Some(0));
    assert_eq!(download_percent(385, Some(1000)), Some(38));
    assert_eq!(download_percent(100, Some(100)), Some(100));
    assert_eq!(download_percent(150, Some(100)), Some(100));
    assert_eq!(download_percent(10, None), None);
    assert_eq!(download_percent(10, Some(0)), None);
}

#[test]
fn streams_an_authenticated_download_to_a_file() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind test server");
    let address = listener.local_addr().expect("test server address");
    let payload = b"installer payload".to_vec();
    let expected = payload.clone();
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept request");
        let mut request = [0_u8; 4096];
        let length = stream.read(&mut request).expect("read request");
        let request = String::from_utf8_lossy(&request[..length]);
        assert!(request.starts_with("GET /download HTTP/1.1"));
        assert!(request
            .to_ascii_lowercase()
            .contains("authorization: bearer credential"));
        write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            payload.len()
        )
        .expect("write response headers");
        stream.write_all(&payload).expect("write response body");
    });

    let directory = tempdir().expect("temp directory");
    let destination = directory.path().join("installer.exe");
    let credentials = StaticCredentials;
    let client = ApiClient::with_http_client(
        format!("http://{address}"),
        &credentials,
        reqwest::Client::builder()
            .no_proxy()
            .build()
            .expect("build HTTP client"),
    )
    .expect("build API client");
    let progress = ProgressSink(Arc::new(Mutex::new(Vec::new())));

    tauri::async_runtime::block_on(client.download_to_file_with_progress(
        "/download",
        &destination,
        |value| progress.record(value),
    ))
    .expect("download response to file");
    server.join().expect("join test server");

    assert_eq!(
        fs::read(destination).expect("read downloaded file"),
        expected
    );
    let progress = progress.0.lock().expect("lock progress");
    assert_eq!(progress.last(), Some(&100));
    assert!(progress.windows(2).all(|pair| pair[0] <= pair[1]));
}
