//! Runs the server binary over the encrypted files of `examples/`, as an editor would, and hovers
//! one value and one metadata line in each format. `sops` must be on PATH.

use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use serde_json::{Value, json};

struct Server {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    next_id: u64,
}

impl Server {
    fn start() -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_sops-lsp"))
            .env("SOPS_AGE_KEY_FILE", examples().join("age-key.txt"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("start the server");
        let stdin = child.stdin.take().expect("stdin");
        let stdout = BufReader::new(child.stdout.take().expect("stdout"));
        let mut server = Self {
            child,
            stdin,
            stdout,
            next_id: 1,
        };
        server.request("initialize", &json!({ "capabilities": {} }));
        server.notify("initialized", &json!({}));
        server
    }

    fn send(&mut self, message: &Value) {
        let body = message.to_string();
        write!(self.stdin, "Content-Length: {}\r\n\r\n{body}", body.len()).expect("write");
        self.stdin.flush().expect("flush");
    }

    fn receive(&mut self) -> Value {
        let mut length = 0;
        loop {
            let mut line = String::new();
            self.stdout.read_line(&mut line).expect("read a header");
            let line = line.trim_end();
            if line.is_empty() {
                break;
            }
            if let Some(value) = line.strip_prefix("Content-Length: ") {
                length = value.parse().expect("a length");
            }
        }
        let mut body = vec![0; length];
        self.stdout.read_exact(&mut body).expect("read a body");
        serde_json::from_slice(&body).expect("JSON")
    }

    fn notify(&mut self, method: &str, params: &Value) {
        self.send(&json!({ "jsonrpc": "2.0", "method": method, "params": params }));
    }

    fn request(&mut self, method: &str, params: &Value) -> Value {
        let id = self.next_id;
        self.next_id += 1;
        self.send(&json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }));
        loop {
            let message = self.receive();
            if message["id"] == id {
                return message["result"].clone();
            }
        }
    }

    /// The text of the hover on the first line of `file` that starts with `line_start`.
    fn hover(&mut self, file: &str, line_start: &str) -> Option<String> {
        let path = examples().join(file);
        let text = std::fs::read_to_string(&path).expect("read an example");
        let line = text
            .lines()
            .position(|line| line.trim_start().starts_with(line_start))
            .unwrap_or_else(|| panic!("{file} has no line that starts with {line_start}"));
        let uri = format!("file://{}", path.display());
        self.notify("textDocument/didOpen", &json!({ "textDocument": { "uri": uri, "languageId": "", "version": 1, "text": text } }),
        );
        let result = self.request("textDocument/hover", &json!({ "textDocument": { "uri": uri }, "position": { "line": line, "character": 0 } }),
        );
        result["contents"]["value"].as_str().map(str::to_string)
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
    }
}

fn examples() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("examples")
}

/// A hover that shows `value`, as the server formats it.
fn shown(value: &str) -> String {
    format!("```\n{value}\n```")
}

#[test]
fn hovers_a_value_in_each_format() {
    let mut server = Server::start();
    assert_eq!(
        server.hover("secrets.yaml", "password:"),
        Some(shown("hunter2"))
    );
    assert_eq!(
        server.hover("secrets.yaml", "api_token:"),
        Some(shown("sk-example-0123456789"))
    );
    assert_eq!(
        server.hover("secrets.json", "\"password\""),
        Some(shown("hunter2"))
    );
    assert_eq!(
        server.hover(".env", "DATABASE_PASSWORD="),
        Some(shown("hunter2"))
    );
    assert_eq!(
        server.hover("secrets.ini", "token"),
        Some(shown("sk-example-0123456789"))
    );
}

#[test]
fn shows_nothing_on_the_sops_metadata() {
    let mut server = Server::start();
    assert_eq!(server.hover("secrets.yaml", "mac:"), None);
    assert_eq!(server.hover("secrets.json", "\"mac\""), None);
    assert_eq!(server.hover(".env", "sops_mac="), None);
    assert_eq!(server.hover("secrets.ini", "mac "), None);
}
