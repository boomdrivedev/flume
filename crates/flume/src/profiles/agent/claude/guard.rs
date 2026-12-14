//! The guard
//! (an-agent-never-submits-merges-or-pushes-and-flume-refuses-each-try): a
//! shell line read as the commands it runs, each by its words, so `sluice
//! submit`, `wt submit`, `wt merge` and `git push` are found wherever the
//! line runs them, after `&&`, in a pipeline, a subshell or `bash -c`,
//! behind variables and behind any command that runs another with its own
//! arguments, and never in a word that only mentions them. `git merge` is
//! never refused: a conflict's fix merges the base into the place's branch.
//! The guard acts only in a place's own session, whose start names the
//! place's branch, and never in a standing role's, whose place has none.
//! It is the early word: the merge queue refuses whatever passes it, a
//! submit from a place's worktree that flume host did not send, by a
//! script among them (a-worktree-names-its-one-submitter).
//!
//! The same walk finds a call to a remote
//! (an-agent-in-a-place-calls-no-git-remote-where-sluice-runs): `git
//! fetch`, `git pull`, `git ls-remote`, and `git remote` whose own
//! subcommand is `update`, wherever the line runs them, never a mention.
//! Every `git fetch` is a call, whatever it names: the guard reads words,
//! never a remote's URL. The hook refuses one only where the place's merge
//! queue keeps the host's copy.

/// The commands `line` runs, each as its words, quotes removed.
pub fn commands(line: &str) -> Vec<Vec<String>> {
    let mut commands = vec![];
    let mut words: Vec<String> = vec![];
    let mut word = String::new();
    let mut in_word = false;
    let mut chars = line.chars().peekable();
    let end_word = |word: &mut String, in_word: &mut bool, words: &mut Vec<String>| {
        if *in_word {
            words.push(std::mem::take(word));
            *in_word = false;
        }
    };
    while let Some(c) = chars.next() {
        match c {
            '\'' => {
                in_word = true;
                for c in chars.by_ref() {
                    if c == '\'' {
                        break;
                    }
                    word.push(c);
                }
            }
            '"' => {
                in_word = true;
                while let Some(c) = chars.next() {
                    match c {
                        '"' => break,
                        '\\' => {
                            if let Some(next) = chars.next() {
                                word.push(next);
                            }
                        }
                        _ => word.push(c),
                    }
                }
            }
            '\\' => {
                in_word = true;
                if let Some(next) = chars.next() {
                    if next != '\n' {
                        word.push(next);
                    }
                }
            }
            '$' if chars.peek() == Some(&'(') => {
                chars.next();
                end_word(&mut word, &mut in_word, &mut words);
                if !words.is_empty() {
                    commands.push(std::mem::take(&mut words));
                }
            }
            ';' | '&' | '|' | '\n' | '(' | ')' | '`' | '{' | '}' => {
                end_word(&mut word, &mut in_word, &mut words);
                if !words.is_empty() {
                    commands.push(std::mem::take(&mut words));
                }
            }
            c if c.is_whitespace() => end_word(&mut word, &mut in_word, &mut words),
            _ => {
                in_word = true;
                word.push(c);
            }
        }
    }
    end_word(&mut word, &mut in_word, &mut words);
    if !words.is_empty() {
        commands.push(words);
    }
    commands
}

/// The index in `args` of its first word that is no option, past the
/// options of `taking` that take a value.
fn subcommand(args: &[String], taking: &[&str]) -> Option<usize> {
    let mut at = 0;
    while let Some(word) = args.get(at) {
        if taking.contains(&word.as_str()) {
            at += 2;
        } else if word.starts_with('-') {
            at += 1;
        } else {
            return Some(at);
        }
    }
    None
}

/// What a walk of a line looks for: the acts flume refuses wherever an
/// agent runs them, or a call to a remote.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Looking {
    Refused,
    Remote,
}

/// git's own options that take a value, before its subcommand.
const GIT_TAKING: [&str; 7] = [
    "-C",
    "-c",
    "--git-dir",
    "--work-tree",
    "--namespace",
    "--exec-path",
    "--config-env",
];

/// The act `looking` looks for that git's subcommand `sub` runs, with its
/// own arguments `rest`: `git push`; or `git fetch`, `git pull`, `git
/// ls-remote`, or `git remote update`, `git remote`'s own subcommand read
/// past its options.
fn git_act(sub: &str, rest: &[String], looking: Looking) -> Option<String> {
    match (looking, sub) {
        (Looking::Refused, "push") => Some("git push".to_string()),
        (Looking::Remote, "fetch" | "pull" | "ls-remote") => Some(format!("git {sub}")),
        (Looking::Remote, "remote") => subcommand(rest, &[])
            .filter(|at| rest[*at] == "update")
            .map(|_| "git remote update".to_string()),
        _ => None,
    }
}

/// The act `looking` looks for that the command `words` runs, if it runs
/// one. A program is looked for at each of the command's words, so no
/// command that runs another with its own arguments hides it: `env`,
/// `sudo`, `timeout`, `devenv shell --`, `nix develop -c`, `direnv exec`,
/// `mise exec --`, `npx`, `pnpm exec`, `uv run` or any other. A quoted
/// text is one word, so a mention is never a program; the options and
/// subcommand of a program the guard reads are its own, never a program.
fn act(words: &[String], looking: Looking) -> Option<String> {
    let refusing = looking == Looking::Refused;
    let mut at = 0;
    while let Some(word) = words.get(at) {
        let args = &words[at + 1..];
        let mut next = at + 1;
        let act = match word.rsplit('/').next().unwrap_or(word) {
            "sh" | "bash" | "zsh" | "dash" | "ksh" => args
                .iter()
                .position(|word| {
                    word.starts_with('-') && !word.starts_with("--") && word.contains('c')
                })
                .and_then(|c| args.get(c + 1))
                .and_then(|script| found(script, looking)),
            "eval" => found(&args.join(" "), looking),
            "git" => subcommand(args, &GIT_TAKING).and_then(|sub| {
                next += sub + 1;
                git_act(&args[sub], &args[sub + 1..], looking)
            }),
            "sluice" => subcommand(args, &["--repository", "-C"]).and_then(|sub| {
                next += sub + 1;
                (refusing && args[sub] == "submit").then(|| "sluice submit".to_string())
            }),
            "wt" => subcommand(args, &["-C", "--config"]).and_then(|sub| {
                next += sub + 1;
                match args[sub].as_str() {
                    "submit" if refusing => Some("wt submit".to_string()),
                    "merge" if refusing => Some("wt merge".to_string()),
                    _ => None,
                }
            }),
            "wt-submit" if refusing => Some("wt submit".to_string()),
            _ => None,
        };
        if act.is_some() {
            return act;
        }
        at = next;
    }
    None
}

/// The first act `looking` looks for that `line` runs.
fn found(line: &str, looking: Looking) -> Option<String> {
    commands(line).iter().find_map(|words| act(words, looking))
}

/// The act flume refuses that `line` runs, the first if it runs several:
/// `sluice submit`, `wt submit`, `wt merge` or `git push`.
pub fn refused(line: &str) -> Option<String> {
    found(line, Looking::Refused)
}

/// The call to a remote that `line` runs, the first if it runs several:
/// `git fetch`, `git pull`, `git ls-remote` or `git remote update`
/// (an-agent-in-a-place-calls-no-git-remote-where-sluice-runs).
pub fn remote_call(line: &str) -> Option<String> {
    found(line, Looking::Remote)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_acts_flume_submits_are_refused_wherever_a_line_runs_them() {
        for (line, act) in [
            ("git push", "git push"),
            ("git add -A && git push origin HEAD", "git push"),
            ("git -C ../other -c a.b=c push --force", "git push"),
            ("cd x; GIT_TRACE=1 git push", "git push"),
            ("echo hi | env -i FOO=1 /usr/bin/git push", "git push"),
            ("(cd sub && git push)", "git push"),
            ("bash -c 'git commit -m x && git push'", "git push"),
            ("echo $(git push)", "git push"),
            ("sluice submit main --no-wait --json", "sluice submit"),
            ("wt submit", "wt submit"),
            ("wt merge main", "wt merge"),
            ("wt-submit", "wt submit"),
            ("timeout 30 git push", "git push"),
        ] {
            assert_eq!(refused(line).as_deref(), Some(act), "{line}");
        }
    }

    #[test]
    fn a_submit_behind_devenv_shell_is_refused() {
        // The line an agent ran at 2026-12-03T02:52:44Z, which the guard
        // let through and which landed its place as cloud submission 86.
        assert_eq!(
            refused("devenv shell -- sluice submit main --no-wait --json").as_deref(),
            Some("sluice submit")
        );
    }

    #[test]
    fn no_command_that_runs_another_hides_a_refused_act() {
        for (line, act) in [
            ("nix develop -c git push", "git push"),
            ("nix develop --command sluice submit main", "sluice submit"),
            ("direnv exec . git push origin HEAD", "git push"),
            ("mise exec -- wt merge main", "wt merge"),
            ("npx wt submit", "wt submit"),
            ("pnpm exec git push", "git push"),
            ("uv run --frozen git -C ../x push", "git push"),
            ("sudo -E nice -n 5 nohup git push", "git push"),
            ("xargs -n1 git push < remotes", "git push"),
            (
                "devenv shell -- bash -c 'sluice submit main'",
                "sluice submit",
            ),
            ("cd x && devenv shell -- wt-submit", "wt submit"),
        ] {
            assert_eq!(refused(line).as_deref(), Some(act), "{line}");
        }
    }

    #[test]
    fn a_merge_and_a_mention_are_not_refused() {
        for line in [
            "git switch fix/a && git merge 4f2a9c1",
            "git merge origin/main",
            "devenv shell -- git merge origin/main",
            "git -C wt merge origin/main",
            "echo 'git push is refused here'",
            "grep -n \"sluice submit\" README.md",
            "devenv shell -- grep -n 'sluice submit' README.md",
            "devenv shell -- boom search 'git push'",
            "git log --grep push",
            "git help push",
            "git commit -m 'push the parser on'",
            "sluice status --json",
            "devenv shell -- sluice exec main -- moon run flume:test",
            "wt list",
            "",
        ] {
            assert_eq!(refused(line), None, "{line}");
        }
    }

    #[test]
    fn calls_to_a_remote_are_found_wherever_a_line_runs_them() {
        for (line, act) in [
            ("git fetch", "git fetch"),
            ("git -C ../x -c a.b=c fetch --all", "git fetch"),
            ("git pull --rebase", "git pull"),
            ("git ls-remote --symref origin HEAD", "git ls-remote"),
            ("git remote update", "git remote update"),
            ("git remote -v update origin", "git remote update"),
            ("cd x && git fetch", "git fetch"),
            ("devenv shell -- git pull", "git pull"),
            ("timeout 30 git ls-remote origin", "git ls-remote"),
            ("bash -c 'git fetch && git merge FETCH_HEAD'", "git fetch"),
            ("echo $(git ls-remote origin)", "git ls-remote"),
        ] {
            assert_eq!(remote_call(line).as_deref(), Some(act), "{line}");
        }
    }

    #[test]
    fn no_mention_or_read_of_the_copy_is_a_call_to_a_remote() {
        // Text the guard reads, never an argument list, which the fence of
        // git's calls to a remote reads as a call
        // (a-host-fetches-only-for-an-act-even-under-load).
        let lines = "\
git merge origin/main
git log origin/main
git remote -v
git remote add mirror ../m
echo 'git fetch'
grep -n \"git pull\" README.md
git help fetch
git log --grep fetch
git commit -m 'fetch the base'
sluice refresh main";
        for line in lines.lines() {
            assert_eq!(remote_call(line), None, "{line}");
        }
    }
}
