use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

use serde_json::{json, Value};

/// Ollama's address. It is fixed: voigic talks only to Ollama on this computer.
const OLLAMA: ([u8; 4], u16) = ([127, 0, 0, 1], 11434);

/// The time to connect. Ollama answers at once when it runs.
const CONNECT_TIME: Duration = Duration::from_secs(2);

/// The time to wait for an answer: the first question also loads the model.
const ANSWER_TIME: Duration = Duration::from_secs(300);

/// Why Ollama gave no answer.
#[derive(Debug)]
pub enum OllamaError {
    /// Nothing answers on Ollama's address.
    NotRunning,
    /// Ollama answered with an error, or with something that is not its JSON.
    Failed(String),
}

impl std::fmt::Display for OllamaError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OllamaError::NotRunning => write!(
                f,
                "Ollama is not running on this computer (127.0.0.1:11434)"
            ),
            OllamaError::Failed(reason) => write!(f, "Ollama: {reason}"),
        }
    }
}

impl std::error::Error for OllamaError {}

/// Decodes an HTTP/1.1 body sent in chunks.
fn unchunked(mut body: &[u8]) -> Result<Vec<u8>, OllamaError> {
    let bad = || OllamaError::Failed("a chunked answer that voigic cannot read".to_string());
    let mut out = Vec::new();
    loop {
        let line_end = body.windows(2).position(|w| w == b"\r\n").ok_or_else(bad)?;
        let size_text = std::str::from_utf8(&body[..line_end]).map_err(|_| bad())?;
        let size = usize::from_str_radix(size_text.split(';').next().unwrap_or("").trim(), 16)
            .map_err(|_| bad())?;
        body = &body[line_end + 2..];
        if size == 0 {
            return Ok(out);
        }
        out.extend_from_slice(body.get(..size).ok_or_else(bad)?);
        body = body.get(size + 2..).ok_or_else(bad)?;
    }
}

/// Sends one request to Ollama and reads its JSON answer.
fn request(method: &str, path: &str, body: Option<&Value>) -> Result<Value, OllamaError> {
    let address = SocketAddr::from(OLLAMA);
    let mut stream =
        TcpStream::connect_timeout(&address, CONNECT_TIME).map_err(|_| OllamaError::NotRunning)?;
    let failed = |error: std::io::Error| OllamaError::Failed(error.to_string());
    stream.set_read_timeout(Some(ANSWER_TIME)).map_err(failed)?;
    let payload = body.map(Value::to_string).unwrap_or_default();
    let head = format!(
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:11434\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        payload.len()
    );
    stream.write_all(head.as_bytes()).map_err(failed)?;
    stream.write_all(payload.as_bytes()).map_err(failed)?;
    let mut answer = Vec::new();
    stream.read_to_end(&mut answer).map_err(failed)?;
    let split = answer
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or_else(|| OllamaError::Failed("an answer with no body".to_string()))?;
    let headers = String::from_utf8_lossy(&answer[..split]).to_ascii_lowercase();
    let raw = &answer[split + 4..];
    let body = if headers.contains("transfer-encoding: chunked") {
        unchunked(raw)?
    } else {
        raw.to_vec()
    };
    let value: Value = serde_json::from_slice(&body)
        .map_err(|_| OllamaError::Failed(String::from_utf8_lossy(&body).into_owned()))?;
    let status_ok = headers
        .lines()
        .next()
        .is_some_and(|status| status.contains(" 200"));
    if !status_ok {
        let reason = value["error"]
            .as_str()
            .unwrap_or("an error with no message");
        return Err(OllamaError::Failed(reason.to_string()));
    }
    Ok(value)
}

/// The models that Ollama has, by name.
///
/// # Returns
///
/// The names, such as `qwen3:8b`, in Ollama's order.
///
/// # Errors
///
/// Returns [`OllamaError`] when Ollama does not run or fails.
pub fn model_names() -> Result<Vec<String>, OllamaError> {
    let tags = request("GET", "/api/tags", None)?;
    Ok(tags["models"]
        .as_array()
        .map(|models| {
            models
                .iter()
                .filter_map(|model| model["name"].as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default())
}

/// Asks a model one question and gets an answer in the JSON shape of `schema` (Ollama's
/// structured outputs). The model does not think aloud, and its temperature is low.
///
/// # Parameters
///
/// - `model`: the model name.
/// - `system`: the instructions.
/// - `question`: the question.
/// - `schema`: the JSON schema of the answer.
///
/// # Returns
///
/// The answer.
///
/// # Errors
///
/// Returns [`OllamaError`] when Ollama does not run, fails, or the answer is not JSON.
pub fn chat_json(
    model: &str,
    system: &str,
    question: &str,
    schema: &Value,
) -> Result<Value, OllamaError> {
    let answer = request(
        "POST",
        "/api/chat",
        Some(&json!({
            "model": model,
            "messages": [
                { "role": "system", "content": system },
                { "role": "user", "content": question },
            ],
            "format": schema,
            "stream": false,
            "think": false,
            "options": { "temperature": 0.2 },
        })),
    )?;
    let content = answer["message"]["content"].as_str().unwrap_or_default();
    serde_json::from_str(content)
        .map_err(|_| OllamaError::Failed(format!("the model did not answer in JSON: {content}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_chunked_body() {
        assert_eq!(
            unchunked(b"4\r\n{\"a\"\r\n3\r\n:1}\r\n0\r\n\r\n").unwrap(),
            b"{\"a\":1}"
        );
        assert!(unchunked(b"zz\r\n").is_err());
    }
}
