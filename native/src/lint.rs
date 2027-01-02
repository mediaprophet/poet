//! VibeScript static linter (T62).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum LintSeverity {
    Warning,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LintIssue {
    pub line: usize,
    pub severity: LintSeverity,
    pub message: String,
}

const BUILTIN_NAMES: &[&str] = &[
    "null",
    "true",
    "false",
    "time",
    "pulse",
    "capability",
    "graph",
    "math",
];

fn byte_offset_to_line(source: &str, offset: u32) -> usize {
    let clamped = (offset as usize).min(source.len());
    1 + source.as_bytes()[..clamped]
        .iter()
        .filter(|&&b| b == b'\n')
        .count()
}

/// Run static lint checks plus canonical `vibe::diagnose` (AST, type, and effect checking)
/// and `vibe::diagnose_nomenclature` warnings on VibeScript source code.
pub fn lint_source(source: &str) -> Vec<LintIssue> {
    let mut issues = Vec::new();

    if !source.trim().is_empty() {
        let report = vibe::diagnose(source);
        if !report.valid {
            if !report.errors.is_empty() {
                for diag in &report.errors {
                    let line = byte_offset_to_line(source, diag.span.start);
                    let message = match &diag.suggested_fix {
                        Some(fix) => format!("{:?}: {} (fix: {})", diag.code, diag.message, fix),
                        None => format!("{:?}: {}", diag.code, diag.message),
                    };
                    issues.push(LintIssue {
                        line,
                        severity: LintSeverity::Error,
                        message,
                    });
                }
            } else if let Some(diag) = &report.error {
                let line = byte_offset_to_line(source, diag.span.start);
                issues.push(LintIssue {
                    line,
                    severity: LintSeverity::Error,
                    message: format!("{:?}: {}", diag.code, diag.message),
                });
            }
        }

        for warn in vibe::diagnose_nomenclature(source) {
            let line = byte_offset_to_line(source, warn.span.start);
            issues.push(LintIssue {
                line,
                severity: LintSeverity::Warning,
                message: format!(
                    "nomenclature [{}]: {} (prefer '{}')",
                    warn.code, warn.message, warn.replacement
                ),
            });
        }
    }

    let mut let_bindings = Vec::new(); // (name, line_num, used)
    let mut returned_in_block = false;

    for (idx, raw_line) in source.lines().enumerate() {
        let line_num = idx + 1;
        let trimmed = raw_line.trim();

        if trimmed.starts_with("//") || trimmed.is_empty() {
            continue;
        }

        // Check for unreachable code after return
        if returned_in_block {
            if trimmed.starts_with('}') {
                returned_in_block = false;
            } else {
                issues.push(LintIssue {
                    line: line_num,
                    severity: LintSeverity::Warning,
                    message: format!("unreachable code after return: '{trimmed}'"),
                });
            }
        }

        if trimmed.starts_with("return ") || trimmed == "return;" || trimmed == "return" {
            returned_in_block = true;
        }

        // Check for let bindings
        if trimmed.starts_with("let ") || trimmed.starts_with("let mut ") {
            let rest = if trimmed.starts_with("let mut ") {
                &trimmed["let mut ".len()..]
            } else {
                &trimmed["let ".len()..]
            };

            if let Some(eq_pos) = rest.find('=') {
                let name = rest[..eq_pos].trim().to_string();
                if BUILTIN_NAMES.contains(&name.as_str()) {
                    issues.push(LintIssue {
                        line: line_num,
                        severity: LintSeverity::Warning,
                        message: format!("binding '{name}' shadows built-in name"),
                    });
                }
                let_bindings.push((name, line_num, false));
            }
        } else {
            // Check if any previously declared let binding is used on this line
            for (name, _, used) in &mut let_bindings {
                if trimmed.contains(name.as_str()) {
                    *used = true;
                }
            }
        }
    }

    // Check for unused bindings
    for (name, line_num, used) in let_bindings {
        if !used && !name.starts_with('_') {
            issues.push(LintIssue {
                line: line_num,
                severity: LintSeverity::Warning,
                message: format!("unused binding '{name}' (prefix with '_' to silence)"),
            });
        }
    }

    issues
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lint_detects_unused_binding() {
        let src = "let unused_var = 42;\nlet used_var = 1;\nreturn used_var;\n";
        let issues = lint_source(src);
        assert!(issues
            .iter()
            .any(|i| i.message.contains("unused binding 'unused_var'")));
        assert!(!issues
            .iter()
            .any(|i| i.message.contains("unused binding 'used_var'")));
    }

    #[test]
    fn lint_detects_unreachable_code() {
        let src = "return 1;\nlet x = 2;\n";
        let issues = lint_source(src);
        assert!(issues
            .iter()
            .any(|i| i.message.contains("unreachable code after return")));
    }

    #[test]
    fn lint_detects_builtin_shadowing() {
        let src = "let time = 100;\nreturn time;\n";
        let issues = lint_source(src);
        assert!(issues
            .iter()
            .any(|i| i.message.contains("shadows built-in name")));
    }

    #[test]
    fn lint_reports_vibe_diagnose_type_effect_and_capability_errors() {
        // Missing capability("pulse.publish") triggers E300 from vibe::diagnose
        let undeclared = "effect fn run() {\n  pulse.publish(\"topic\", 1);\n}\n";
        let issues = lint_source(undeclared);
        assert!(
            issues
                .iter()
                .any(|i| i.severity == LintSeverity::Error && i.message.contains("E300")),
            "expected E300 error from vibe::diagnose, got {issues:?}"
        );

        // Type mismatch triggers E100 from vibe::diagnose
        let bad_type = "let bad = 1 + true;\n";
        let type_issues = lint_source(bad_type);
        assert!(
            type_issues
                .iter()
                .any(|i| i.severity == LintSeverity::Error && i.message.contains("E100")),
            "expected E100 error from vibe::diagnose, got {type_issues:?}"
        );

        // Clean checked program produces zero errors
        let clean = "fn double(x: i64) -> i64 {\n  let y = x * 2;\n  return y;\n}\n";
        let clean_issues = lint_source(clean);
        assert!(
            clean_issues.is_empty(),
            "expected zero lint issues on clean program, got {clean_issues:?}"
        );
    }

    #[test]
    fn lint_reports_vibe_diagnose_nomenclature_warnings() {
        let legacy_term = concat!("true", "form");
        let src = format!("// Legacy {legacy_term} label\nfn ok() -> i64 {{ return 1; }}\n");
        let issues = lint_source(&src);
        assert!(
            issues.iter().any(|i| {
                i.severity == LintSeverity::Warning
                    && i.message.contains("nomenclature")
                    && i.message.contains("Characterized Form")
            }),
            "expected nomenclature warning from vibe::diagnose_nomenclature, got {issues:?}"
        );
    }
}
