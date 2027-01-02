//! Multiline block completeness scanner and REPL meta-commands (`:help`, `:type`,
//! `:env`, `:capabilities`, `:history`, `:reset`, `:quit`) for Poet's VibeScript REPL.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. All rights reserved.
//! License: CC BY-NC-ND 4.0.

use std::collections::BTreeSet;
use std::io::{self, Write};
use vibe::session::{SessionLimits, SourceSession};
use vibe::{
    check_cell, parse_cell, parse_program, Budget, DiagCode, Engine, Env, Item, LocalHost, Stmt,
    Value,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockCompleteness {
    /// All `{`, `(`, `[` delimiters and `/* ... */` block comments are balanced.
    Complete,
    /// One or more open `{`, `(`, `[` delimiters or `/* ... */` comments remain unclosed.
    Incomplete,
    /// Mismatched closing delimiter (`}`, `)`, `]`); submit immediately for syntax error reporting.
    Malformed,
}

/// Scans VibeScript source tracking open `{`, `(`, `[` outside `"..."` strings and
/// `//` / `/* ... */` comments so multiline `fn` / `if` / record blocks buffer cleanly.
pub fn scan_multiline_completeness(source: &str) -> BlockCompleteness {
    let bytes = source.as_bytes();
    let mut i = 0;
    let mut stack: Vec<u8> = Vec::new();
    let mut in_string = false;
    let mut in_block_comment = false;

    while i < bytes.len() {
        let b = bytes[i];
        if in_block_comment {
            if b == b'*' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
                in_block_comment = false;
                i += 2;
                continue;
            }
            i += 1;
            continue;
        }
        if in_string {
            if b == b'\\' {
                i = (i + 2).min(bytes.len());
                continue;
            }
            if b == b'"' {
                in_string = false;
            }
            i += 1;
            continue;
        }

        if b == b'/' && i + 1 < bytes.len() {
            if bytes[i + 1] == b'/' {
                i += 2;
                while i < bytes.len() && bytes[i] != b'\n' {
                    i += 1;
                }
                continue;
            }
            if bytes[i + 1] == b'*' {
                in_block_comment = true;
                i += 2;
                continue;
            }
        }

        match b {
            b'"' => in_string = true,
            b'{' | b'(' | b'[' => stack.push(b),
            b'}' => {
                if stack.pop() != Some(b'{') {
                    return BlockCompleteness::Malformed;
                }
            }
            b')' => {
                if stack.pop() != Some(b'(') {
                    return BlockCompleteness::Malformed;
                }
            }
            b']' => {
                if stack.pop() != Some(b'[') {
                    return BlockCompleteness::Malformed;
                }
            }
            _ => {}
        }
        i += 1;
    }

    if in_block_comment || !stack.is_empty() {
        BlockCompleteness::Incomplete
    } else {
        BlockCompleteness::Complete
    }
}

pub fn vibe_value_type_name(val: &Value) -> &'static str {
    match val {
        Value::Null => "Null",
        Value::Bool(_) => "Bool",
        Value::I64(_) => "i64",
        Value::U64(_) => "u64",
        Value::F64(_) => "f64",
        Value::String(_) => "String",
        Value::List(_) => "List",
        Value::Record(_) => "Record",
        Value::Quantity(_) => "Quantity",
        Value::Iri(_) | Value::Prefixed(_) => "Iri",
        Value::Blank(_) => "BlankNode",
        Value::QuinRef(_) => "QuinRef",
        Value::Enum(_) => "Enum",
        Value::Lambda(_) => "Lambda",
        _ => "Value",
    }
}

#[derive(Default)]
pub struct ReplMetaState {
    pub history: Vec<String>,
    pub bound_vars: BTreeSet<String>,
    pub bound_fns: BTreeSet<String>,
}

impl ReplMetaState {
    pub fn record_accepted_submission(&mut self, source: &str) {
        self.history.push(source.to_string());
        if let Ok(prog) = parse_program(source) {
            for item in &prog.items {
                match item {
                    Item::Statement(Stmt::Let { name, .. }) => {
                        self.bound_vars.insert(name.clone());
                    }
                    Item::Const(c) => {
                        self.bound_vars.insert(c.name.clone());
                    }
                    Item::Cell(c) => {
                        self.bound_vars.insert(c.name.clone());
                    }
                    Item::Function(f) => {
                        self.bound_fns.insert(f.name.clone());
                    }
                    _ => {}
                }
            }
        }
    }

    pub fn clear(&mut self) {
        self.bound_vars.clear();
        self.bound_fns.clear();
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetaCommandAction {
    NotMetaCommand,
    HandledContinue,
    Quit,
}

pub fn handle_meta_command(
    trimmed: &str,
    grants: &[String],
    session: &mut SourceSession,
    meta: &mut ReplMetaState,
    pending_buffer: &mut String,
    out: &mut impl Write,
) -> io::Result<MetaCommandAction> {
    if trimmed == "exit" || trimmed == "quit" || trimmed == ":quit" || trimmed == ":q" {
        return Ok(MetaCommandAction::Quit);
    }
    if !trimmed.starts_with(':') {
        return Ok(MetaCommandAction::NotMetaCommand);
    }

    if trimmed == ":help" || trimmed == ":h" {
        writeln!(out, "Poet VibeScript REPL commands:")?;
        writeln!(out, "  :help            Show this command reference")?;
        writeln!(out, "  :type <expr>     Inspect the static/evaluated type of <expr>")?;
        writeln!(out, "  :env             List bindings and functions in the active session")?;
        writeln!(out, "  :capabilities    Show host-admitted capability grants")?;
        writeln!(out, "  :history         Show numbered submission history")?;
        writeln!(out, "  :reset           Clear multiline buffer and reset session bindings")?;
        writeln!(out, "  :quit            Exit the REPL")?;
        return Ok(MetaCommandAction::HandledContinue);
    }

    if trimmed == ":capabilities" {
        if grants.is_empty() {
            writeln!(out, "Granted capabilities: none")?;
        } else {
            writeln!(out, "Granted capabilities: {}", grants.join(", "))?;
        }
        return Ok(MetaCommandAction::HandledContinue);
    }

    if trimmed == ":history" {
        if meta.history.is_empty() {
            writeln!(out, "History is empty.")?;
        } else {
            for (idx, entry) in meta.history.iter().enumerate() {
                let single_line = entry.replace('\n', " ");
                writeln!(out, "  {}: {}", idx + 1, single_line)?;
            }
        }
        return Ok(MetaCommandAction::HandledContinue);
    }

    if trimmed == ":reset" {
        pending_buffer.clear();
        meta.clear();
        *session = SourceSession::new(grants.to_vec(), SessionLimits::default());
        writeln!(out, "Session reset.")?;
        return Ok(MetaCommandAction::HandledContinue);
    }

    if trimmed == ":env" {
        if meta.bound_vars.is_empty() && meta.bound_fns.is_empty() {
            writeln!(out, "Environment is empty.")?;
        } else {
            for f in &meta.bound_fns {
                writeln!(out, "  fn {f}")?;
            }
            for name in &meta.bound_vars {
                if let Some(val) = session.value(name) {
                    let mut_kw = if session.is_mutable(name) { "mut " } else { "" };
                    let ty = vibe_value_type_name(val);
                    writeln!(out, "  {mut_kw}{name}: {ty} = {val}")?;
                } else if let Some(ty) = session.binding_type(name) {
                    writeln!(out, "  {name}: {ty}")?;
                }
            }
        }
        return Ok(MetaCommandAction::HandledContinue);
    }

    if trimmed == ":type" || trimmed.starts_with(":type ") {
        let expr_src = trimmed.strip_prefix(":type").unwrap_or("").trim();
        if expr_src.is_empty() {
            writeln!(out, "Usage: :type <expr>")?;
            return Ok(MetaCommandAction::HandledContinue);
        }
        let report = infer_expr_type_display(expr_src, session, meta);
        writeln!(out, "{report}")?;
        return Ok(MetaCommandAction::HandledContinue);
    }

    writeln!(
        out,
        "Unknown command '{trimmed}'. Type :help for available commands."
    )?;
    Ok(MetaCommandAction::HandledContinue)
}

fn infer_expr_type_display(
    expr_src: &str,
    session: &SourceSession,
    meta: &ReplMetaState,
) -> String {
    if meta.bound_fns.contains(expr_src) {
        return format!("{expr_src} : fn");
    }
    if let Some(val) = session.value(expr_src) {
        return format!("{expr_src} : {}", vibe_value_type_name(val));
    }
    if let Some(ty) = session.binding_type(expr_src) {
        return format!("{expr_src} : {ty}");
    }

    let cell_src = if expr_src.starts_with('=') {
        expr_src.to_string()
    } else {
        format!("= {expr_src}")
    };

    match parse_cell(&cell_src) {
        Ok(parsed) => match check_cell(&parsed) {
            Ok(_) => {
                let mut probe_host = LocalHost::default();
                let mut probe_env = Env::default();
                for name in &meta.bound_vars {
                    if let Some(val) = session.value(name) {
                        probe_env.vars.insert(name.clone(), val.clone());
                    }
                }
                let mut engine = Engine::new(&mut probe_host, Budget::default());
                match engine.eval_expr(&parsed, &mut probe_env) {
                    Ok(val) => format!("{expr_src} : {}", vibe_value_type_name(&val)),
                    Err(diag) => format!("Type error ({:?}): {}", diag.code, diag.message),
                }
            }
            Err(diag) if diag.code == DiagCode::E200 => match session.prepare(expr_src) {
                Ok(_) => format!("{expr_src} : Effect"),
                Err(p_diag) => format!("Type error ({:?}): {}", p_diag.code, p_diag.message),
            },
            Err(diag) => format!("Type error ({:?}): {}", diag.code, diag.message),
        },
        Err(parse_diag) => match session.prepare(expr_src) {
            Ok(_) => format!("{expr_src} : Statement"),
            Err(_) => format!(
                "Type error ({:?}): {}",
                parse_diag.code, parse_diag.message
            ),
        },
    }
}
