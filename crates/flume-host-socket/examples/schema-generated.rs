//! `host-socket:schema-generated`: fails naming each file of
//! `src/generated/` that is not what weir's generator writes now from
//! `sockets/flume-host/` of the pinned copy of the published schemas, which
//! `FLUME_PUBLISHED_SCHEMAS` names, and fails naming the variable where it
//! is unset or empty. It runs no test and writes nothing, so the gate runs
//! it. With `--write`, it writes `src/generated/` as weir's generator
//! writes it.

#[path = "schema-generated/check.rs"]
mod check;

use std::process::ExitCode;

fn run(write: bool) -> Result<ExitCode, String> {
    let value = std::env::var_os(check::VARIABLE);
    let generated = check::generated();
    if write {
        check::write(value.as_deref(), &generated)?;
        println!(
            "schema-generated: wrote {} from the pinned schema",
            generated.display()
        );
        return Ok(ExitCode::SUCCESS);
    }
    let found = check::differences(value.as_deref(), &generated)?;
    if found.is_empty() {
        println!(
            "schema-generated: {} is what weir writes from the pinned schema",
            generated.display()
        );
        return Ok(ExitCode::SUCCESS);
    }
    for difference in found {
        eprintln!("schema-generated: {difference}");
    }
    eprintln!(
        "schema-generated: rewrite it with `devenv shell -- cargo run --locked -p flume-host-socket --example schema-generated -- --write`"
    );
    Ok(ExitCode::FAILURE)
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
