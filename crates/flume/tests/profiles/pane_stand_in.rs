//! A terminal's pane that a command runs in, with a stand-in for its
//! terminal's program that writes down each call, for a test of the binary
//! that names no tool itself (code-outside-a-profile-names-no-tool).

use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;

/// A stream of the host's whose terminal is the pane's.
pub const STREAM: &str = "[streams.desk]\nmultiplexer = \"herdr\"\n";

/// How the pane's address begins, up to what stands for its socket.
pub const ADDRESS: &str = "herdr:w1:p2@";

/// Where the terminal's server listens, in the home folder.
pub const SOCKET: &str = ".config/herdr/herdr.sock";

/// How a prompt that is sent to the pane is called.
pub const PROMPTS: &str = "agent prompt w1:p2 ";

/// Writes the stand-in into `bin`: it adds each call to `calls`, its
/// server's socket first, and gives the pane as one whose agent idles.
pub fn stand_in(bin: &Path, calls: &Path) {
    let program = bin.join("herdr");
    let script = format!(
        r#"#!/bin/sh
echo "$HERDR_SOCKET_PATH $*" >> "{}"
case "$1 $2" in
"pane get") echo '{{"result":{{"pane":{{"pane_id":"w1:p2","agent":"claude","agent_status":"idle"}}}}}}' ;;
*) echo '{{"result":{{}}}}' ;;
esac
"#,
        calls.display()
    );
    std::fs::write(&program, script).expect("the stand-in for the terminal");
    let runs = std::fs::Permissions::from_mode(0o755);
    std::fs::set_permissions(program, runs).expect("it runs");
}

/// What the terminal sets for a command in the pane, whose server listens at
/// `socket`.
pub fn variables(socket: &str) -> [(&str, &str); 2] {
    [("HERDR_PANE_ID", "w1:p2"), ("HERDR_SOCKET_PATH", socket)]
}
