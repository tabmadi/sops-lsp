//! A language server for SOPS-encrypted files. It shows decrypted values and never writes them.
//! Zed has no `will_save_wait_until`, so the server cannot re-encrypt before a save. It leaves buffers alone, per ADR-1000.

mod decrypt;

use std::collections::HashMap;
use std::sync::Mutex;

use tower_lsp_server::jsonrpc::Result;
use tower_lsp_server::ls_types::{
    DidChangeTextDocumentParams, DidCloseTextDocumentParams, DidOpenTextDocumentParams, Hover,
    HoverContents, HoverParams, HoverProviderCapability, InitializeParams, InitializeResult,
    MarkupContent, MarkupKind, ServerCapabilities, ServerInfo, TextDocumentSyncCapability,
    TextDocumentSyncKind, Uri,
};
use tower_lsp_server::{LanguageServer, LspService, Server};

struct Backend {
    /// The `sops` binary, from `initialization_options`. It is not always on PATH: a
    /// version-managed install is reachable only through a shim or an absolute path.
    sops: Mutex<String>,
    /// The ciphertext as the editor holds it. Hover reads the key names from here rather than
    /// from disk, so an unsaved edit does not misattribute a value.
    documents: Mutex<HashMap<Uri, String>>,
}

impl LanguageServer for Backend {
    async fn initialize(&self, params: InitializeParams) -> Result<InitializeResult> {
        if let Some(path) = sops_path(params.initialization_options.as_ref()) {
            *self.sops.lock().expect("sops lock") = path;
        }
        Ok(InitializeResult {
            server_info: Some(ServerInfo {
                name: env!("CARGO_PKG_NAME").to_string(),
                version: Some(env!("CARGO_PKG_VERSION").to_string()),
            }),
            capabilities: ServerCapabilities {
                text_document_sync: Some(TextDocumentSyncCapability::Kind(
                    TextDocumentSyncKind::FULL,
                )),
                hover_provider: Some(HoverProviderCapability::Simple(true)),
                ..Default::default()
            },
            offset_encoding: None,
        })
    }

    async fn shutdown(&self) -> Result<()> {
        Ok(())
    }

    /// Recording the buffer is all an open does. An encrypted file is not a defect, so nothing
    /// here publishes a diagnostic against it.
    async fn did_open(&self, params: DidOpenTextDocumentParams) {
        let doc = params.text_document;
        self.documents
            .lock()
            .expect("documents lock")
            .insert(doc.uri, doc.text);
    }

    async fn did_change(&self, params: DidChangeTextDocumentParams) {
        // Full sync: the last change carries the whole document.
        if let Some(change) = params.content_changes.into_iter().next_back() {
            self.documents
                .lock()
                .expect("documents lock")
                .insert(params.text_document.uri, change.text);
        }
    }

    async fn did_close(&self, params: DidCloseTextDocumentParams) {
        self.documents
            .lock()
            .expect("documents lock")
            .remove(&params.text_document.uri);
        decrypt::forget(&params.text_document.uri);
    }

    async fn hover(&self, params: HoverParams) -> Result<Option<Hover>> {
        let position = params.text_document_position_params;
        let uri = position.text_document.uri;
        let line_number = position.position.line as usize;

        let Some(text) = self
            .documents
            .lock()
            .expect("documents lock")
            .get(&uri)
            .cloned()
        else {
            return Ok(None);
        };
        if !is_sops_encrypted(&text) {
            return Ok(None);
        }
        let Some(key) = key_at(&text, line_number) else {
            return Ok(None);
        };

        let sops = self.sops.lock().expect("sops lock").clone();
        let value = match decrypt::value_of(&sops, &uri, &key, line_number) {
            Ok(Some(value)) => format!("```\n{value}\n```"),
            Ok(None) => return Ok(None),
            // The reason a decrypt failed is the useful half, such as a missing key or a stale recipient.
            // It never contains file content.
            Err(reason) => format!("**sops**: {reason}"),
        };

        Ok(Some(Hover {
            contents: HoverContents::Markup(MarkupContent {
                kind: MarkupKind::Markdown,
                value,
            }),
            range: None,
        }))
    }
}

/// The `sops.path` an editor passed in `initialization_options`. Nothing between a settings file
/// and this process expands `~`, and a path written by hand is where a `~` appears.
fn sops_path(options: Option<&serde_json::Value>) -> Option<String> {
    let path = options?.get("sops")?.get("path")?.as_str()?.trim();
    (!path.is_empty()).then(|| expand_home(path))
}

fn expand_home(path: &str) -> String {
    let Some(rest) = path.strip_prefix("~/") else {
        return path.to_string();
    };
    match std::env::var("HOME") {
        Ok(home) if !home.is_empty() => format!("{}/{rest}", home.trim_end_matches('/')),
        _ => path.to_string(),
    }
}

/// A SOPS file carries its metadata with a `mac`: a `sops` block in YAML, JSON and INI, and
/// `sops_` keys in dotenv. Both markers are required: a document that merely mentions sops is a
/// document about SOPS, not an encrypted one.
fn is_sops_encrypted(text: &str) -> bool {
    let has_block = text.contains("\nsops:")
        || text.starts_with("sops:")
        || text.contains("\"sops\":")
        || text.contains("[sops]");
    let has_dotenv_metadata = text.starts_with("sops_mac=") || text.contains("\nsops_mac=");
    (has_block && text.contains("mac")) || has_dotenv_metadata
}

/// The key and the rest of a line that assigns a value: `key: value` in YAML and JSON,
/// `KEY=value` in dotenv, and `key = value` in INI. The first separator wins, because an
/// encrypted value holds both `:` and `=`.
pub(crate) fn split_assignment(line: &str) -> Option<(&str, &str)> {
    let at = line.find([':', '='])?;
    let key = line[..at].trim().trim_matches(['"', '\'']);
    Some((key, &line[at + 1..]))
}

/// The key a line assigns to, in every text format of SOPS. A line of the SOPS metadata yields
/// nothing: those values are not secrets and reporting them as such teaches the reader the
/// wrong thing.
fn key_at(text: &str, line_number: usize) -> Option<String> {
    let lines: Vec<&str> = text.lines().collect();
    let line = lines.get(line_number)?;
    let trimmed = line.trim_start();
    if trimmed.starts_with(['#', ';', '[']) || in_sops_block(&lines, line_number) {
        return None;
    }
    let (key, rest) = split_assignment(line)?;
    if rest.trim().is_empty() || key.is_empty() || key.contains(char::is_whitespace) {
        return None;
    }
    let is_dotenv_metadata = key.starts_with("sops_")
        && trimmed
            .get(key.len()..)
            .is_some_and(|rest| rest.starts_with('='));
    if is_dotenv_metadata {
        return None;
    }
    Some(key.to_string())
}

/// Whether a line sits under the top-level `sops:` key, by indentation, or in the `[sops]`
/// section of an INI file.
fn in_sops_block(lines: &[&str], line_number: usize) -> bool {
    let section = lines[..=line_number]
        .iter()
        .rev()
        .map(|line| line.trim())
        .find(|line| line.starts_with('[') && line.ends_with(']'));
    if section == Some("[sops]") {
        return true;
    }
    let indent = |line: &str| line.len() - line.trim_start().len();
    if indent(lines[line_number]) == 0 {
        return lines[line_number].trim_start().starts_with("sops:");
    }
    lines[..line_number]
        .iter()
        .rev()
        .find(|line| !line.trim().is_empty() && indent(line) == 0)
        .is_some_and(|line| line.trim_start().starts_with("sops:"))
}

#[tokio::main]
async fn main() {
    let (service, socket) = LspService::new(|_client| Backend {
        sops: Mutex::new("sops".to_string()),
        documents: Mutex::new(HashMap::new()),
    });
    Server::new(tokio::io::stdin(), tokio::io::stdout(), socket)
        .serve(service)
        .await;
}

#[cfg(test)]
mod tests {
    use super::{is_sops_encrypted, key_at, sops_path};

    const ENCRYPTED: &str = concat!(
        "database_url: ENC[AES256_GCM,data:abc,type:str]\n",
        "nested:\n",
        "    smtp_password: ENC[AES256_GCM,data:def,type:str]\n",
        "sops:\n",
        "    age: []\n",
        "    mac: ENC[AES256_GCM,data:ghi,type:str]\n",
        "    version: 3.13.1\n",
    );

    #[test]
    fn recognises_an_encrypted_document() {
        assert!(is_sops_encrypted(ENCRYPTED));
        assert!(is_sops_encrypted(
            "{\"a\":\"ENC[x]\",\"sops\":{\"mac\":\"ENC[y]\"}}"
        ));
    }

    #[test]
    fn leaves_plain_documents_alone() {
        assert!(!is_sops_encrypted("key: value\n"));
        assert!(!is_sops_encrypted("# How to use sops with mac keychains\n"));
    }

    #[test]
    fn reads_the_key_a_line_assigns_to() {
        assert_eq!(key_at(ENCRYPTED, 0).as_deref(), Some("database_url"));
        assert_eq!(key_at(ENCRYPTED, 2).as_deref(), Some("smtp_password"));
    }

    #[test]
    fn ignores_lines_that_assign_nothing() {
        // `nested:` opens a mapping, and the blank tail is past the end.
        assert_eq!(key_at(ENCRYPTED, 1), None);
        assert_eq!(key_at(ENCRYPTED, 99), None);
    }

    #[test]
    fn reads_the_configured_sops_path() {
        let options = serde_json::json!({"sops": {"path": "/opt/bin/sops"}});
        assert_eq!(sops_path(Some(&options)).as_deref(), Some("/opt/bin/sops"));
    }

    #[test]
    fn expands_a_leading_tilde() {
        // SAFETY: single-threaded test process; no other thread reads the environment.
        unsafe { std::env::set_var("HOME", "/home/someone") };
        let options = serde_json::json!({"sops": {"path": "~/bin/sops"}});
        assert_eq!(
            sops_path(Some(&options)).as_deref(),
            Some("/home/someone/bin/sops")
        );
        let absolute = serde_json::json!({"sops": {"path": "/usr/bin/sops"}});
        assert_eq!(sops_path(Some(&absolute)).as_deref(), Some("/usr/bin/sops"));
    }

    #[test]
    fn falls_back_when_no_path_is_configured() {
        assert_eq!(sops_path(None), None);
        assert_eq!(sops_path(Some(&serde_json::json!({}))), None);
        assert_eq!(
            sops_path(Some(&serde_json::json!({"sops": {"path": "  "}}))),
            None
        );
    }

    const DOTENV: &str = concat!(
        "# comment\n",
        "API_TOKEN=ENC[AES256_GCM,data:abc,type:str]\n",
        "sops_mac=ENC[AES256_GCM,data:def,type:str]\n",
        "sops_version=3.13.1\n",
    );

    const INI: &str = concat!(
        "[database]\n",
        "password = ENC[AES256_GCM,data:abc,type:str]\n",
        "[sops]\n",
        "mac = ENC[AES256_GCM,data:def,type:str]\n",
        "version = 3.13.1\n",
    );

    #[test]
    fn recognises_dotenv_and_ini_documents() {
        assert!(is_sops_encrypted(DOTENV));
        assert!(is_sops_encrypted(INI));
        assert!(!is_sops_encrypted("API_TOKEN=plain\n"));
    }

    #[test]
    fn reads_dotenv_and_ini_keys() {
        assert_eq!(key_at(DOTENV, 1).as_deref(), Some("API_TOKEN"));
        assert_eq!(key_at(INI, 1).as_deref(), Some("password"));
    }

    #[test]
    fn ignores_dotenv_and_ini_metadata() {
        assert_eq!(key_at(DOTENV, 0), None, "a comment");
        assert_eq!(key_at(DOTENV, 2), None, "sops_mac");
        assert_eq!(key_at(DOTENV, 3), None, "sops_version");
        assert_eq!(key_at(INI, 0), None, "a section header");
        assert_eq!(key_at(INI, 3), None, "the [sops] section");
        assert_eq!(key_at(INI, 4), None, "the [sops] section");
    }

    #[test]
    fn ignores_the_sops_metadata_block() {
        for line in 3..=6 {
            assert_eq!(key_at(ENCRYPTED, line), None, "line {line} is metadata");
        }
    }
}
