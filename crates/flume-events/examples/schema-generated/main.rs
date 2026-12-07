//! `events:schema-generated`: fails naming each file of `src/generated/`
//! that is not what weir's generator writes from `schema/` now. It runs no
//! test and writes nothing, so the gate runs it.

mod check;

use std::process::ExitCode;

fn main() -> ExitCode {
    let generated = check::generated();
    match check::differences(&generated) {
        Ok(found) if found.is_empty() => {
            println!(
                "schema-generated: {} is what weir writes from the schema",
                generated.display()
            );
            ExitCode::SUCCESS
        }
        Ok(found) => {
            for difference in found {
                eprintln!("schema-generated: {difference}");
            }
            eprintln!(
                "schema-generated: rewrite it with `weir schema gen crates/flume-events/schema --rust crates/flume-events/src/generated`"
            );
            ExitCode::FAILURE
        }
        Err(why) => {
            eprintln!("schema-generated: {why}");
            ExitCode::FAILURE
        }
    }
}
