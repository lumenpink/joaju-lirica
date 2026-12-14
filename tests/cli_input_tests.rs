//! CLI input handling (issue #46): JSON contract input is detected
//! by its first non-whitespace character, and invalid UTF-8 on stdin
//! is a clean error instead of a panic.

use std::io::Write;
use std::process::{Command, Stdio};

fn run_cli(args: &[&str], stdin_bytes: &[u8]) -> (String, String, Option<i32>) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_joaju-lirica"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn joaju-lirica CLI");
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(stdin_bytes)
        .unwrap();
    let out = child.wait_with_output().unwrap();
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.code(),
    )
}

#[test]
fn pretty_printed_json_input_is_a_contract_input() {
    let pretty = "{\n  \"texto\": \"Amor é fogo que arde sem se ver\",\n  \"overrides\": []\n}\n";
    let (stdout, _, code) = run_cli(&["--json"], pretty.as_bytes());
    assert_eq!(code, Some(0));
    // The analyzed verse is the poem inside the JSON, not the JSON
    // source lines scanned as verses.
    assert!(
        stdout.contains("\"original\": \"Amor é fogo que arde sem se ver\""),
        "{stdout}"
    );
    assert!(stdout.contains("\"schema_version\""), "{stdout}");
}

#[test]
fn compact_json_with_directive_line_inside_text_is_a_contract_input() {
    let compact = "{\"texto\": \"%% nota solta\\nAmor é fogo que arde sem se ver\"}";
    let (stdout, _, code) = run_cli(&["--json"], compact.as_bytes());
    assert_eq!(code, Some(0));
    assert!(
        stdout.contains("\"original\": \"Amor é fogo que arde sem se ver\""),
        "{stdout}"
    );
}

#[test]
fn json_input_routes_even_without_the_json_flag() {
    let compact = "{\"texto\": \"Amor é fogo que arde sem se ver\"}";
    let (stdout, _, code) = run_cli(&[], compact.as_bytes());
    assert_eq!(code, Some(0));
    assert!(stdout.contains("\"schema_version\""), "{stdout}");
}

#[test]
fn invalid_json_object_is_a_clean_error() {
    let (stdout, _, code) = run_cli(&["--json"], b"{isto nao e json}");
    assert_eq!(code, Some(1));
    assert!(stdout.contains("\"erro\""), "{stdout}");
    assert!(stdout.contains("entrada_invalida"), "{stdout}");
}

#[test]
fn invalid_utf8_on_stdin_is_a_clean_error_not_a_panic() {
    let (stdout, stderr, code) = run_cli(&["--json"], b"Amor \xff\xfe fogo");
    assert_eq!(code, Some(1), "stdout={stdout} stderr={stderr}");
    assert!(stderr.contains("utf8_invalido"), "{stderr}");
    assert!(!stderr.contains("panicked"), "{stderr}");
    let _ = stdout;
}

#[test]
fn directive_problems_warn_on_stderr_in_human_mode() {
    let bloco = "%% rima=talvez\n%% inventada=1\nAmor é fogo que arde sem se ver\n";
    let (_, stderr, code) = run_cli(&[], bloco.as_bytes());
    assert_eq!(code, Some(0));
    assert!(stderr.contains("rima"), "{stderr}");
    assert!(stderr.contains("desconhecida"), "{stderr}");
}
