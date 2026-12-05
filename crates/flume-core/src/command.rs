//! A command stage's run (223, 224;
//! a-command-stage-runs-one-declared-command-in-place-of-an-agent): the
//! run's script, which the core writes into the place's own folder and the
//! stream's terminal runs as a program, so no process of flume's is the
//! command's parent. The script runs flume's launcher, `flume ack
//! launched`, with the command's words, which compares the start's record
//! with its environment and becomes the command; keeps the command's
//! output whole in the run's folder; and tells flume the command's exit
//! by `flume ack exited`.

use flume_seams::Identity;

/// The folder of the place's own folder `folder` that holds a run's
/// script, its launcher's word, its output and its exit, under `ran/`, the
/// run's identity its name with each `/` written `%` (223).
pub fn run_folder(folder: &str, identity: &Identity) -> String {
    format!(
        "{}/ran/{}",
        folder.trim_end_matches('/'),
        identity.to_string().replace('/', "%")
    )
}

/// The run's script within its folder.
pub const SCRIPT: &str = "run";

/// The launcher's word within the run's folder: whether the start matched.
pub const LAUNCHED: &str = "launched.json";

/// The command's exit within the run's folder.
pub const EXIT: &str = "exit.json";

/// The command's output, kept whole, within the run's folder.
pub const OUTPUT: &str = "output.log";

/// The exit status the braces of the script keep, until `ack exited` is
/// told it.
pub const CODE: &str = "code";

/// `word` single-quoted whole, a `'` in it written `'\''`, so no shell
/// reads any of it.
fn quoted(word: &str) -> String {
    format!("'{}'", word.replace('\'', "'\\''"))
}

/// The text of a run's script, from flume's launcher by its absolute path
/// `launcher`, the run's folder `ran` and the command's `words`, each
/// single-quoted (223; design 5). It runs `<launcher> ack launched --
/// <words>` inside braces that keep its status in `code`, both of the
/// braces' streams piped through `tee` into `output.log`, so a person who
/// watches sees the output and the folder keeps it whole; then it becomes
/// `<launcher> ack exited <code>`. A script that is killed tells nothing,
/// and the terminal reads its run stopped with no exit recorded.
pub fn run_script(launcher: &str, ran: &str, words: &[String]) -> String {
    let launcher = quoted(launcher);
    let at = |file: &str| quoted(&format!("{ran}/{file}"));
    let words: Vec<String> = words.iter().map(|word| quoted(word)).collect();
    format!(
        "#!/bin/sh\n\
         # flume's run of a command stage: its launcher checks the start and becomes the\n\
         # command, whose output is kept whole beside this script, and then flume is told\n\
         # the command's exit.\n\
         {{ {launcher} ack launched -- {words}; printf '%s\\n' \"$?\" > {code}; }} 2>&1 | tee {output}\n\
         exec {launcher} ack exited \"$(cat {code})\"\n",
        words = words.join(" "),
        code = at(CODE),
        output = at(OUTPUT),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The words a run's script hands its launcher come back as given,
    /// each word's quotes, `$HOME`, backtick and `;` read by no shell, and
    /// the exit it records is the launcher's status (223; design 5).
    #[test]
    fn the_run_script_quotes_each_word() {
        let scratch = std::env::temp_dir().join(format!(
            "flume-run-script-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |since| since.as_nanos())
        ));
        let ran = scratch.join("a run's folder");
        std::fs::create_dir_all(&ran).expect("the run's folder");
        // A stand-in launcher that prints each of its arguments on a line
        // of its own, then exits 3 where it is asked to launch.
        let launcher = scratch.join("flume");
        std::fs::write(
            &launcher,
            "#!/bin/sh\nfor word in \"$@\"; do printf '[%s]\\n' \"$word\"; done\n[ \"$2\" = launched ] && exit 3\nexit 0\n",
        )
        .expect("the stand-in launcher");
        std::fs::set_permissions(
            &launcher,
            std::os::unix::fs::PermissionsExt::from_mode(0o755),
        )
        .expect("the launcher made executable");
        let words: Vec<String> = [
            "/r/places/update--one/.config/bin/move",
            "a word with spaces",
            "it's",
            "$HOME",
            "`date`",
            "a; touch gone",
            "",
        ]
        .map(str::to_string)
        .to_vec();
        let ran_text = ran.to_string_lossy().into_owned();
        let script = run_script(&launcher.to_string_lossy(), &ran_text, &words);
        let path = ran.join(SCRIPT);
        std::fs::write(&path, &script).expect("the script");
        let output = std::process::Command::new("/bin/sh")
            .arg(&path)
            .current_dir(&scratch)
            .env("HOME", "/nowhere")
            .output()
            .expect("sh runs the script");
        assert!(output.status.success(), "{output:?}");
        let mut expected: Vec<String> = ["ack", "launched", "--"].map(str::to_string).to_vec();
        expected.extend(words.iter().cloned());
        let kept = std::fs::read_to_string(ran.join(OUTPUT)).expect("the output kept");
        let printed: Vec<String> = kept
            .lines()
            .map(|line| {
                line.trim_start_matches('[')
                    .trim_end_matches(']')
                    .to_string()
            })
            .collect();
        assert_eq!(printed, expected, "{script}");
        assert_eq!(
            std::fs::read_to_string(ran.join(CODE)).expect("the code kept"),
            "3\n"
        );
        let told: Vec<String> = String::from_utf8_lossy(&output.stdout)
            .lines()
            .map(str::to_string)
            .collect();
        assert!(
            told.ends_with(&["[ack]".into(), "[exited]".into(), "[3]".into()]),
            "{told:?}"
        );
        assert!(!scratch.join("gone").exists(), "a word was run");
        let _ = std::fs::remove_dir_all(&scratch);
    }
}
