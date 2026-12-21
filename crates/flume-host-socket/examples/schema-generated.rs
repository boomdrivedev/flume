//! `host-socket:schema-generated`: fails naming each file of
//! `src/generated/` that is not what weir's generator writes now from the
//! version folders of `sockets/flume-host/` in the pinned copy of the
//! published schemas, which `FLUME_PUBLISHED_SCHEMAS` names, and fails
//! naming the variable where it is unset or empty. It runs no test and
//! writes nothing but its scratch folder under the target folder, so the
//! gate runs it. With `--write`, it writes `src/generated/` as weir's
//! generator writes it.

#[path = "schema-generated/check.rs"]
mod check;

use std::path::PathBuf;
use std::process::ExitCode;

/// A scratch folder of this run's own under the target folder: the
/// example runs from `<target>/<profile>/examples/`.
fn scratch() -> Result<PathBuf, String> {
    let me = std::env::current_exe().map_err(|error| format!("this example's path: {error}"))?;
    let target = me
        .ancestors()
        .nth(3)
        .ok_or_else(|| format!("{}: no target folder above it", me.display()))?;
    Ok(target.join("tmp").join(format!(
        "host-socket-schema-generated-{}",
        std::process::id()
    )))
}

fn run(write: bool) -> Result<ExitCode, String> {
    let value = std::env::var_os(check::VARIABLE);
    // The variable is checked before any folder is made.
    check::pinned()?;
    let scratch = scratch()?;
    let generated = check::generated();
    let outcome = if write {
        check::write(value.as_deref(), &generated, &scratch).map(|()| {
            println!(
                "schema-generated: wrote {} from the pinned schema",
                generated.display()
            );
            ExitCode::SUCCESS
        })
    } else {
        check::differences(value.as_deref(), &generated, &scratch).map(|found| {
            if found.is_empty() {
                println!(
                    "schema-generated: {} is what weir writes from the pinned schema",
                    generated.display()
                );
                return ExitCode::SUCCESS;
            }
            for difference in found {
                eprintln!("schema-generated: {difference}");
            }
            eprintln!(
                "schema-generated: rewrite it with `devenv shell -- cargo run --locked -p flume-host-socket --example schema-generated -- --write`"
            );
            ExitCode::FAILURE
        })
    };
    let _ = std::fs::remove_dir_all(&scratch);
    outcome
}

fn main() -> ExitCode {
    let mut write = false;
    for argument in std::env::args().skip(1) {
        if argument == "--write" {
            write = true;
        } else {
            eprintln!("schema-generated: {argument}: the one argument is --write");
            return ExitCode::FAILURE;
        }
    }
    run(write).unwrap_or_else(|why| {
        eprintln!("schema-generated: {why}");
        ExitCode::FAILURE
    })
}
