mod rules;

use anyhow::Context;
use clap::Parser;
use rules::pod_security::check_manifest;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser, Debug)]
#[command(name = "kestrel-lint", version, about = "Static policy linter for Kubernetes manifests")]
struct Args {
    /// Path to YAML manifest file
    #[arg(short, long)]
    file: PathBuf,

    /// Treat warnings as errors (fail CI)
    #[arg(long)]
    strict: bool,
}

fn run(args: Args) -> anyhow::Result<ExitCode> {
    let content = fs::read_to_string(&args.file)
        .with_context(|| format!("Failed to read {}", args.file.display()))?;

    let findings = check_manifest(&args.file, &content)?;
    let mut has_error = false;
    let mut has_warn = false;

    for f in &findings {
        if f.severity == "ERROR" {
            has_error = true;
        } else if f.severity == "WARN" {
            has_warn = true;
        }
        println!("[{}] {} ({}): {}", f.severity, f.rule_id, f.file, f.message);
    }

    if has_error || (args.strict && has_warn) {
        return Ok(ExitCode::from(1));
    }

    Ok(ExitCode::SUCCESS)
}

fn main() -> ExitCode {
    let args = Args::parse();
    match run(args) {
        Ok(code) => code,
        Err(err) => {
            eprintln!("error: {err:#}");
            ExitCode::from(2)
        }
    }
}
