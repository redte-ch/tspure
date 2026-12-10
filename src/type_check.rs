use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};

use serde::Deserialize;
use serde_json::{Map, Value, json};
use tspure::core::subset::Violation;

const SCRIPT: &str = include_str!("type_check.js");

#[derive(Deserialize)]
#[serde(untagged)]
enum Line {
    Missing {
        missing: String,
    },
    Unsupported {
        unsupported: String,
    },
    File {
        index: usize,
        errors: Vec<Diagnostic>,
    },
}

#[derive(Deserialize)]
struct Diagnostic {
    line: usize,
    code: String,
    message: String,
}

pub fn type_check(
    files: &[PathBuf],
    options: Map<String, Value>,
    mut on_file: impl FnMut(usize, Vec<Violation>),
) -> Result<(), String> {
    let mut child = Command::new("node")
        .args(["-e", SCRIPT])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|error| {
            format!(
                "tspure: cannot run node ({error}). Install Node.js to type-check .pure.ts files."
            )
        })?;
    let input = json!({ "files": files, "options": options });
    child
        .stdin
        .take()
        .ok_or("tspure: cannot write to node")?
        .write_all(input.to_string().as_bytes())
        .map_err(|error| format!("tspure: cannot write to node ({error})"))?;
    let stdout = child.stdout.take().ok_or("tspure: cannot read from node")?;
    for line in BufReader::new(stdout).lines() {
        let line = line.map_err(|error| format!("tspure: cannot read from node ({error})"))?;
        match serde_json::from_str(&line) {
            Ok(Line::File { index, errors }) => {
                on_file(index, errors.into_iter().map(violation).collect())
            }
            Ok(Line::Unsupported { unsupported }) => {
                return Err(format!(
                    "tspure: typescript {unsupported} has no compiler API. tspure needs TypeScript 5: npm install --save-dev typescript@5"
                ));
            }
            Ok(Line::Missing { missing }) => {
                return Err(format!(
                    "tspure: cannot find the {missing} package. Install it in your project: npm install --save-dev {missing}"
                ));
            }
            Err(error) => {
                return Err(format!(
                    "tspure: unexpected answer from node ({error}): {line}"
                ));
            }
        }
    }
    let status = child
        .wait()
        .map_err(|error| format!("tspure: node did not finish ({error})"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("tspure: node failed ({status})"))
    }
}

fn violation(diagnostic: Diagnostic) -> Violation {
    Violation {
        line: diagnostic.line,
        message: diagnostic.message,
        code: Some(diagnostic.code),
    }
}
