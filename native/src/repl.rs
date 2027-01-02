//! VibeScript interactive REPL (T62).

use std::io::{self, BufRead, Write};
use vibe::session::{SessionLimits, SourceSession, SubmissionError, SubmissionResult};
#[cfg(test)]
use vibe::{
    check_cell, check_program, parse_cell, parse_program, Diagnostic, Engine, Env, LocalHost, Value,
};
use vibe::{Budget, Host};
#[path = "repl_commands.rs"]
pub(crate) mod commands;
#[path = "repl_sheet_host.rs"]
pub(crate) mod sheet_host;

/// Evaluate a single REPL line/cell within a persistent host and environment.
#[cfg(test)]
pub fn eval_line(line: &str, host: &mut impl Host, env: &mut Env) -> Result<Value, Diagnostic> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return Ok(Value::Null);
    }

    // Choose a mode using parsing only. A complete program (including a
    // semicolon-terminated expression) uses program checking. An explicit '='
    // always selects a Pure cell. Never retry after checking or evaluation:
    // even a failed host call may already have committed an external effect.
    if !trimmed.starts_with('=') {
        if let Ok(program) = parse_program(trimmed) {
            check_program(&program)?;
            let mut engine = Engine::new(host, Budget::default());
            return engine.eval_program(&program, env);
        }
    }

    let cell_src = if trimmed.starts_with('=') {
        trimmed.to_string()
    } else {
        format!("= {trimmed}")
    };

    let expr = parse_cell(&cell_src)?;
    check_cell(&expr)?;
    let mut engine = Engine::new(host, Budget::default());
    engine.eval_expr(&expr, env)
}

/// Evaluate once through the canonical persistent checked source gateway.
/// The caller supplies a session whose actual grants were admitted by its host.
pub fn eval_session_line(
    line: &str,
    host: &mut impl Host,
    session: &mut SourceSession,
) -> Result<SubmissionResult, SubmissionError> {
    session.submit(line, host, Budget::default())
}

/// Parse explicit host-level local grants; source requests are separate.
pub fn parse_repl_grants(args: &[String]) -> Result<Vec<String>, String> {
    let mut grants = Vec::new();
    let mut index = 0;
    while index < args.len() {
        if args[index] != "--grant" {
            return Err(format!("unknown repl option: {}", args[index]));
        }
        let cap = args
            .get(index + 1)
            .filter(|s| !s.trim().is_empty() && !s.starts_with("--"))
            .ok_or_else(|| "--grant requires an explicit capability identifier".to_string())?;
        if !grants.contains(cap) {
            grants.push(cap.clone());
        }
        index += 2;
    }
    Ok(grants)
}

/// Host-admitted local capability profile. Source requests never grant authority.
/// This local host profile is not external project/provider authorization.
pub fn run_repl_with_grants(grants: Vec<String>) -> io::Result<()> {
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    let reader = stdin.lock();
    run_repl_with_io(grants, reader, &mut stdout)
}

/// Interactive REPL driver over generic `BufRead` and `Write` streams supporting
/// multiline incomplete-block buffering (`{`, `(`, `[` outside strings/comments)
/// and `:help`, `:type <expr>`, `:env`, `:capabilities`, `:history`, `:reset`, `:quit`.
pub fn run_repl_with_io<R: BufRead, W: Write>(
    grants: Vec<String>,
    mut reader: R,
    out: &mut W,
) -> io::Result<()> {
    writeln!(out, "Poet — VibeScript REPL v{}", vibe::LANGUAGE_VERSION)?;
    writeln!(out, "Vibe is the language; Poet is this creative shell.")?;
    writeln!(
        out,
        "Type an expression, multiline block, or :help for REPL commands. Type :quit or Ctrl+D to exit.\n"
    )?;
    writeln!(
        out,
        "Local REPL grants: {}",
        if grants.is_empty() {
            "none".to_string()
        } else {
            grants.join(", ")
        }
    )?;

    let mut host = sheet_host::ReplHost::new(grants.clone());
    let mut session = SourceSession::new(grants.clone(), SessionLimits::default());
    let mut meta = commands::ReplMetaState::default();
    let mut pending = String::new();

    loop {
        if pending.is_empty() {
            write!(out, "vibe> ")?;
        } else {
            write!(out, "  ... ")?;
        }
        out.flush()?;

        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 {
            if !pending.trim().is_empty() {
                host.begin_submission();
                match eval_session_line(pending.trim(), &mut host, &mut session) {
                    Ok(result) => {
                        meta.record_accepted_submission(pending.trim());
                        writeln!(out, "{}", result.value)?;
                    }
                    Err(error) => {
                        writeln!(out, "Error: {}", error.diagnostic.message)?;
                    }
                }
            }
            break;
        }

        let trimmed = line.trim();
        if pending.is_empty() {
            if trimmed.is_empty() {
                continue;
            }
            match commands::handle_meta_command(
                trimmed,
                &grants,
                &mut session,
                &mut meta,
                &mut pending,
                out,
            )? {
                commands::MetaCommandAction::Quit => break,
                commands::MetaCommandAction::HandledContinue => continue,
                commands::MetaCommandAction::NotMetaCommand => {}
            }
        } else if trimmed == ":reset" {
            commands::handle_meta_command(
                trimmed,
                &grants,
                &mut session,
                &mut meta,
                &mut pending,
                out,
            )?;
            continue;
        } else if trimmed == ":quit" || trimmed == ":q" {
            break;
        }

        if !pending.is_empty() {
            pending.push('\n');
        }
        pending.push_str(line.trim_end_matches(&['\r', '\n'][..]));

        if commands::scan_multiline_completeness(&pending)
            == commands::BlockCompleteness::Incomplete
        {
            continue;
        }

        let submission = std::mem::take(&mut pending);
        let sub_trimmed = submission.trim();
        if sub_trimmed.is_empty() {
            continue;
        }

        host.begin_submission();
        match eval_session_line(sub_trimmed, &mut host, &mut session) {
            Ok(result) => {
                meta.record_accepted_submission(sub_trimmed);
                writeln!(out, "{}", result.value)?;
            }
            Err(error) => {
                writeln!(out, "Error: {}", error.diagnostic.message)?;
                if error.host_reconciliation_required {
                    writeln!(
                        out,
                        "Host outcome requires reconciliation; no retry was attempted."
                    )?;
                }
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use vibe::{DiagCode, Span};

    #[derive(Default)]
    struct FailingSealHost {
        calls: usize,
        local: LocalHost,
    }

    fn seal_failure(span: Span) -> Diagnostic {
        Diagnostic::new(DiagCode::E600, span, "seal failed after dispatch")
            .with_fix("inspect the original request before retrying")
            .with_evidential(0.25, 0.75)
    }

    impl Host for FailingSealHost {
        fn graph_query(
            &mut self,
            args: &[Value],
            take: u64,
            span: Span,
        ) -> Result<Value, Diagnostic> {
            self.local.graph_query(args, take, span)
        }

        fn graph_stage(&mut self, term: &Value, span: Span) -> Result<Value, Diagnostic> {
            self.local.graph_stage(term, span)
        }

        fn graph_commit(&mut self, span: Span) -> Result<Value, Diagnostic> {
            self.local.graph_commit(span)
        }

        fn aura_validate(
            &mut self,
            node: &Value,
            shape: &Value,
            span: Span,
        ) -> Result<Value, Diagnostic> {
            self.local.aura_validate(node, shape, span)
        }

        fn pulse_publish(
            &mut self,
            topic: &str,
            payload: &Value,
            span: Span,
        ) -> Result<Value, Diagnostic> {
            self.local.pulse_publish(topic, payload, span)
        }

        fn quin_seal(
            &mut self,
            _subject: u64,
            _predicate: u64,
            _object: u64,
            _context: u64,
            span: Span,
        ) -> Result<Value, Diagnostic> {
            self.calls += 1;
            Err(seal_failure(span))
        }
    }

    const SEAL: &str = "quin.statement(subject: 1, predicate: 2, object: 3, context: 4)";

    #[test]
    fn failing_host_call_runs_once_in_each_mode() {
        for source in [SEAL.to_string(), format!("= {SEAL}"), format!("{SEAL};")] {
            let mut host = FailingSealHost::default();
            let mut env = Env::default();
            let error = eval_line(&source, &mut host, &mut env).unwrap_err();
            assert_eq!(host.calls, 1, "source: {source}");
            assert_eq!(error, seal_failure(error.span), "source: {source}");
        }
    }

    #[test]
    fn authorized_effectful_program_is_not_checked_as_a_pure_cell() {
        let mut host = LocalHost::default();
        let mut env = Env::default();
        eval_line(
            "requires [ capability(\"pulse.publish\") ]; pulse.publish(\"once\", 1);",
            &mut host,
            &mut env,
        )
        .unwrap();
        assert_eq!(host.published, ["once"]);
    }

    #[test]
    fn program_check_failure_does_not_dispatch() {
        let mut host = LocalHost::default();
        let mut env = Env::default();
        let error = eval_line("pulse.publish(\"denied\", 1);", &mut host, &mut env).unwrap_err();
        assert_eq!(error.code, DiagCode::E300);
        assert!(host.published.is_empty());
    }

    #[test]
    fn explicit_cell_does_not_fall_back_to_program() {
        let mut host = LocalHost::default();
        let mut env = Env::default();
        let error = eval_line("= pulse.publish(\"denied\", 1);", &mut host, &mut env).unwrap_err();
        assert_eq!(error.code, DiagCode::E200);
        assert!(host.published.is_empty());
    }

    #[test]
    fn malformed_program_does_not_execute_a_valid_prefix() {
        let mut host = LocalHost::default();
        let mut env = Env::default();
        assert!(eval_line(
            "requires [ capability(\"pulse.publish\") ]; pulse.publish(\"never\", 1); let =",
            &mut host,
            &mut env,
        )
        .is_err());
        assert!(host.published.is_empty());
        assert!(env.vars.is_empty());
    }

    #[test]
    fn failed_program_keeps_effects_without_replaying_them() {
        let mut host = LocalHost::default();
        let mut env = Env::default();
        let error = eval_line(
            "requires [ capability(\"pulse.publish\") ]; pulse.publish(\"committed\", 1); missing;",
            &mut host,
            &mut env,
        )
        .unwrap_err();
        assert_eq!(error.code, DiagCode::E600);
        assert_eq!(error.message, "undefined missing");
        assert_eq!(host.published, ["committed"]);
    }

    #[test]
    fn declarations_survive_later_submissions() {
        let mut host = LocalHost::default();
        let mut env = Env::default();
        eval_line("let a: i64 = 10;", &mut host, &mut env).unwrap();
        assert_eq!(
            eval_line("a * 2", &mut host, &mut env).unwrap(),
            Value::I64(20)
        );
    }

    #[test]
    fn bare_condition_enforces_strict_bool_condition() {
        let mut host = LocalHost::default();
        let mut env = Env::default();
        assert_eq!(
            eval_line("if false { 1 } else { 2 }", &mut host, &mut env).unwrap(),
            Value::I64(2)
        );
        assert_eq!(
            eval_line("if 0 { 1 } else { 2 }", &mut host, &mut env)
                .unwrap_err()
                .code,
            vibe::DiagCode::E100
        );
    }

    #[test]
    fn repl_eval_simple_math() {
        let mut host = LocalHost::default();
        let mut env = Env::default();
        let val = eval_line("1 + 2 * 3", &mut host, &mut env).unwrap();
        assert_eq!(val, Value::I64(7));
    }

    #[test]
    fn repl_maintains_env_bindings() {
        let mut host = LocalHost::default();
        let mut env = Env::default();
        env.vars.insert("a".into(), Value::I64(10));
        let val = eval_line("a * 2", &mut host, &mut env).unwrap();
        assert_eq!(val, Value::I64(20));
    }

    #[test]
    fn multiline_scanner_ignores_delimiters_inside_strings_and_comments() {
        use super::commands::{scan_multiline_completeness, BlockCompleteness};

        assert_eq!(
            scan_multiline_completeness("fn add(a: i64, b: i64) -> i64 {"),
            BlockCompleteness::Incomplete
        );
        assert_eq!(
            scan_multiline_completeness("fn add(a: i64, b: i64) -> i64 {\n  return a + b;\n}"),
            BlockCompleteness::Complete
        );
        // Unbalanced '{' inside a string or '//' comment must NOT mark line incomplete
        assert_eq!(
            scan_multiline_completeness("let s = \"unbalanced { [ (\"; // comment { ["),
            BlockCompleteness::Complete
        );
        // Unclosed block comment stays incomplete until '*/'
        assert_eq!(
            scan_multiline_completeness("let x = 1; /* multi-line"),
            BlockCompleteness::Incomplete
        );
        assert_eq!(
            scan_multiline_completeness("let x = 1; /* multi-line\nclosed */"),
            BlockCompleteness::Complete
        );
        assert_eq!(
            scan_multiline_completeness("let bad = [1, 2);"),
            BlockCompleteness::Malformed
        );
    }

    #[test]
    fn repl_buffers_multiline_blocks_and_executes_all_colon_commands() {
        let input = "\
fn triple(n: i64) -> i64 {\n\
  let factor = 3;\n\
  return n * factor;\n\
}\n\
let base: i64 = 14;\n\
if base > 10 {\n\
  triple(base)\n\
} else {\n\
  0\n\
}\n\
:help\n\
:type base\n\
:type base + 6\n\
:type \"hello\"\n\
:env\n\
:capabilities\n\
:history\n\
:reset\n\
:env\n\
:quit\n\
let unreachable_after_quit = 99;\n";

        let mut output = Vec::new();
        run_repl_with_io(
            vec!["pulse.publish".to_string()],
            io::Cursor::new(input.as_bytes()),
            &mut output,
        )
        .expect("REPL session completes cleanly");

        let transcript = String::from_utf8(output).unwrap();
        assert!(
            transcript.contains("  ... "),
            "multiline blocks must show continuation prompt: {transcript}"
        );
        assert!(
            transcript.contains("42"),
            "multiline fn + multiline if must evaluate triple(14) == 42: {transcript}"
        );
        assert!(
            transcript.contains(":type <expr>") && transcript.contains(":reset"),
            ":help must list REPL commands: {transcript}"
        );
        assert!(
            transcript.contains("base : i64"),
            ":type base must report i64: {transcript}"
        );
        assert!(
            transcript.contains("base + 6 : i64"),
            ":type base + 6 must report i64: {transcript}"
        );
        assert!(
            transcript.contains("\"hello\" : String"),
            ":type \"hello\" must report String: {transcript}"
        );
        assert!(
            transcript.contains("fn triple") && transcript.contains("base: i64 = 14"),
            ":env must display defined function and binding: {transcript}"
        );
        assert!(
            transcript.contains("Granted capabilities: pulse.publish"),
            ":capabilities must display active grants: {transcript}"
        );
        assert!(
            transcript.contains("1: fn triple"),
            ":history must display numbered submissions: {transcript}"
        );
        assert!(
            transcript.contains("Session reset.") && transcript.contains("Environment is empty."),
            ":reset must clear session environment: {transcript}"
        );
        assert!(
            !transcript.contains("99"),
            ":quit must terminate loop before trailing input: {transcript}"
        );
    }
}





#[cfg(test)]
#[path = "repl_sheet_host_tests.rs"]
mod sheet_host_tests;

