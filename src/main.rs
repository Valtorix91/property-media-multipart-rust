mod domain;
mod infrai_client;

use domain::{choose_upload, object_key, MediaKind, MediaUpload, UploadDecision};
use infrai_client::InfraiClient;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

const BUCKET: &str = "property-media";

fn response(body: &str) -> String {
    format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", body.len(), body)
}

fn handle(stream: TcpStream) {
    let mut reader = BufReader::new(stream);
    let mut headers = String::new();
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 {
            return;
        }
        headers.push_str(&line);
        if line == "\r\n" {
            break;
        }
    }
    let content_length = headers
        .lines()
        .find_map(|line| line.strip_prefix("Content-Length:")?.trim().parse::<usize>().ok())
        .unwrap_or(0);
    let mut body_bytes = vec![0; content_length];
    if reader.read_exact(&mut body_bytes).is_err() {
        return;
    }
    let body = String::from_utf8_lossy(&body_bytes);
    let mut stream = reader.into_inner();
    let upload = MediaUpload {
        property_id: "property-1".into(),
        subject_id: "request-9".into(),
        kind: MediaKind::MaintenanceRequest,
        object_name: "leak-photo.jpg".into(),
        content_type: "image/jpeg".into(),
        bytes: body.len(),
    };
    let decision = choose_upload(&upload);
    let plan = match decision {
        UploadDecision::Multipart { part_size, parts } => format!("{{\"mode\":\"multipart\",\"part_size\":{part_size},\"parts\":{parts},\"key\":\"{}\"}}", object_key(&upload)),
        UploadDecision::Direct => format!("{{\"mode\":\"direct\",\"key\":\"{}\"}}", object_key(&upload)),
    };
    let _ = stream.write_all(response(&plan).as_bytes());
}

fn main() {
    let client = InfraiClient::from_env().expect("set INFRAI_API_KEY before starting the service");
    client.create_bucket(BUCKET).expect("bucket setup should complete");
    let listener = TcpListener::bind("127.0.0.1:8080").expect("bind service port");
    println!("property media service listening on http://127.0.0.1:8080");
    for stream in listener.incoming().flatten() {
        thread::spawn(|| handle(stream));
    }
}
