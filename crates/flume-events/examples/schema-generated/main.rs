//! `events:schema-generated`: fails naming each file of `src/generated/`
//! and `src/generated-host/` that is not what weir's generator writes now from
//! `stores/flume/` and `stores/flume-host-store/` of the pinned copy of the
//! published schemas, which `FLUME_PUBLISHED_SCHEMAS` names, and fails naming
//! the variable where it is unset or empty. It runs no test and writes
//! nothing, so the gate runs it. With `--write`, it writes both folders as
//! weir's generator writes them.

mod check;

use std::process::ExitCode;

fn run(write: bool) -> Result<ExitCode, String> {
    let value = std::env::var_os(check::VARIABLE);
    let mut fresh = true;
    for store in [check::DRIVE, check::HOST] {
        let generated = store.generated();
        if write {
            store.write(value.as_deref(), &generated)?;
            println!(
                "schema-generated: wrote {} from the pinned schema",
                generated.display()
            );
            continue;
        }
        let found = store.differences(value.as_deref(), &generated)?;
        if found.is_empty() {
            println!(
                "schema-generated: {} is what weir writes from the pinned schema",
                generated.display()
            );
        }
        for difference in found {
            fresh = false;
            eprintln!("schema-generated: {difference}");
        }
    }
    if fresh {
        return Ok(ExitCode::SUCCESS);
    }
    eprintln!(
        "schema-generated: rewrite it with `devenv shell -- cargo run --locked -p flume-events --example schema-generated -- --write`"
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
