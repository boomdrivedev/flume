//! What release a version names, read one way wherever flume compares
//! one: the version, trimmed, is three parts joined by `.`, each of ASCII
//! digits alone, read as numbers so that releases compare part by part.
//! Anything else names none, and so does `0.0.0`, the version an older
//! build of a tool's main names. A merge-queue profile reads
//! the version its tool names through it
//! (flume-hands-no-work-to-a-merge-queue-too-old-to-merge-it-by-itself),
//! and `flume mcp` reads its own release and flume host's through it
//! (an-older-flume-mcp-server-refuses-each-call).

/// The release `version` names, its three parts as numbers; or none,
/// where it is not three parts of ASCII digits joined by `.` or is
/// `0.0.0`.
pub fn of(version: &str) -> Option<(u64, u64, u64)> {
    let part = |part: &str| {
        (!part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
            .then(|| part.parse::<u64>().ok())
            .flatten()
    };
    let mut parts = version.trim().split('.');
    let (Some(major), Some(minor), Some(patch), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return None;
    };
    let release = (part(major)?, part(minor)?, part(patch)?);
    (release != (0, 0, 0)).then_some(release)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_version_names_a_release_of_three_parts_of_digits() {
        assert_eq!(of("0.47.0"), Some((0, 47, 0)));
        assert_eq!(of(" 0.10.2 "), Some((0, 10, 2)));
        // An older build of a tool's main, a pre-release, a word, too few
        // or too many parts, an empty part and nothing name no release.
        for none in ["0.0.0", "0.114.0-rc.1", "dev", "1.2", "1.2.3.4", "1..3", ""] {
            assert_eq!(of(none), None, "{none:?} names no release");
        }
        // Parts compare as numbers, not as words.
        assert!(of("0.9.0") < of("0.10.0"));
    }
}
