use super::*;
use flume_events::host;

/// Text of `length` characters that every form takes.
fn long(length: usize) -> String {
    "n".repeat(length)
}

/// The words of the refusal of each name that no form holds, after the field.
const UNFIT: [(&str, &str); 5] = [
    ("", "is empty"),
    ("two\nlines", "has a line break"),
    ("/start", "begins with `/`"),
    ("see /home/someone/a.txt", "holds a path"),
    ("-----BEGIN PRIVATE KEY-----", "a secret"),
];

#[test]
fn the_limits_are_those_of_the_forms_and_one_for_every_list() {
    assert_eq!(Name::FORM.most(), 200);
    assert_eq!(Address::FORM.most(), 200);
    assert_eq!(Branch::FORM.most(), 300);
    assert_eq!(KindName::FORM.most(), 200, "the kind of a PlaceLaunched");
    assert_eq!(KindId::FORM.most(), 300);
    assert_eq!(EntryId::FORM.most(), 64);
    assert_eq!(LaunchId::FORM.most(), 64);
    assert_eq!(TransitionId::FORM.most(), 400);
    assert_eq!(QuestionKey::FORM.most(), 400);
    assert_eq!(ChartPath::FORM.most(), PATH_IN_A_CHART);
    assert_eq!(ChartPath::FORM.holds(), 400);
    let files = v10::SCHEMA.files.iter().chain(host::v1::SCHEMA.files);
    let mut lists = 0;
    for (event, file) in files {
        let form: Value = serde_json::from_str(file).expect("a form");
        for (name, field) in form["properties"].as_object().expect("its fields") {
            let Some(most) = field["maxItems"].as_u64() else {
                continue;
            };
            lists += 1;
            let own = match name.as_str() {
                "repositories" => FORMS.repositories,
                _ => FORMS.items,
            };
            assert_eq!(size(most), own, "{event}.{name}");
            if name == "unanswered_claims" {
                let claim = field["items"]["maxLength"].as_u64();
                assert_eq!(claim.map(size), Some(CLAIM), "{event}.{name}");
            }
        }
    }
    assert!(lists > 20, "{lists} lists in the forms");
    // The computer's own store takes every name that a drive's takes.
    let shared = host::v1::SCHEMA.shared.expect("its shared types");
    let shared: Value = serde_json::from_str(shared).expect("a form");
    for definition in ["address", "branch", "kind", "name", "stage", "words"] {
        let most = shared["$defs"][definition]["maxLength"].as_u64();
        assert_eq!(most.map(size), Some(longest(definition)), "{definition}");
    }
}

#[test]
fn a_name_that_is_asked_for_is_taken_as_it_is_or_refused_by_its_field() {
    let full = long(200);
    assert_eq!(Name::asked("--name", &full).as_deref(), Ok(&*full));
    assert_eq!(
        Name::asked("--name", &long(201)),
        Err("--name has 201 characters, and it has at most 200".into())
    );
    for (name, why) in UNFIT {
        let refused = Name::asked("--name", name).expect_err("no name");
        assert!(refused.starts_with("--name "), "{refused}");
        assert!(refused.contains(why), "{refused}");
        assert!(name.is_empty() || !refused.contains(name), "{refused}");
    }
    let path = long(PATH_IN_A_CHART + 1);
    assert!(ChartPath::asked("a stage", &path[1..]).is_ok());
    assert!(ChartPath::asked("a stage", &path).is_err());
    // A long name with capitals and a digit is no secret.
    let run = "change--Upgrade-the-parser-to-v2-0-of-ABC-123";
    assert!(weir_words::holds(run, Held::MixedRun));
    assert_eq!(Name::asked("a name", run).as_deref(), Ok(run));
    assert_eq!(Address::asked("an address", run).as_deref(), Ok(run));
    assert_eq!(Branch::told(run), run);
    assert!(LaunchId::asked("--id", "lnch_01-a").is_ok());
    assert!(LaunchId::asked("--id", "a b").is_err());
}

#[test]
fn a_name_that_a_tool_gives_stays_or_is_shortened_and_stays_itself() {
    let full = long(200);
    assert_eq!(Name::told(&full), *full);
    assert_eq!(Name::told(""), "unnamed");
    let (one, other) = (long(201), format!("{}m", long(200)));
    let short = Name::told(&one);
    assert_eq!(short.chars().count(), 200);
    assert_eq!(*short, format!("{} {}", long(191), digest(&one)));
    assert_ne!(short, Name::told(&other), "two names stay two");
    let path = "reads[/home/someone/a.txt]";
    let shown = Name::told(path);
    assert!(shown.starts_with("reads[<path>"), "{shown}");
    assert!(shown.ends_with(&digest(path)), "{shown}");
    // Only the word that holds a path is cleaned.
    let run = "Fix-ABC-123-the-parser-of-the-Reader-v2";
    let both = format!("{run} at /home/someone/a.txt");
    let shown = Name::told(&both);
    assert!(shown.starts_with(&format!("{run} at <path>")), "{shown}");
    // Cleaned whole before it is cut: a key whose lines go loses no line first.
    let body = "MIIEpAIBAAKCAQEAu1SU1LfVLPHCozMxH2Mo4lgOEePzNm0tRgeLezV6ffAt0gun";
    let key = format!("-----BEGIN RSA PRIVATE KEY-----\n{body}\n-----END RSA PRIVATE KEY-----");
    for held in [key.clone(), format!("{}{key}", "a ".repeat(90))] {
        let shown = Name::told(&held);
        assert!(!shown.contains(&body[..16]), "{shown}");
        assert_eq!(Name::told(&shown), shown);
    }
    let said = format!("{}{key}", "é".repeat(7990));
    let shown = KeptWords::of(&said, &Known::default()).expect("words");
    assert!(!shown.shown().as_str().contains("BEGIN"), "a part of a key");
    let alone = "one\rtwo";
    assert_eq!(*Name::told(alone), format!("one two {}", digest(alone)));
    let lines = "a check\r\nof two\nlines";
    assert_eq!(
        *Name::told(lines),
        format!("a check of two lines {}", digest(lines))
    );
    for name in [
        &*one,
        path,
        lines,
        "/",
        "//",
        "/start",
        "é".repeat(400).as_str(),
    ] {
        let told = Name::told(name);
        assert_eq!(Name::FORM.fault(&told), None, "{told}");
        assert_eq!(Name::told(&told), told, "one that this gave is unchanged");
    }
}

#[test]
fn a_places_name_leaves_room_for_the_address_of_its_agent() {
    let most = 200 - "place/fix--/0a1b2c3d".len();
    let full = long(most);
    let address = |name: &PlaceName| format!("place/fix--{}/0a1b2c3d", name.as_str());
    let name = PlaceName::asked("--name", "fix", &full).expect("a name");
    assert_eq!(Ok(&name), PlaceName::made("fix", &full).as_ref());
    assert!(Address::asked("an address", &address(&name)).is_ok());
    assert_eq!(
        PlaceName::asked("--name", "fix", &long(most + 1)),
        Err(format!(
            "--name has {} characters, and it has at most {most}",
            most + 1
        ))
    );
    let made = PlaceName::made("fix", &format!("{full}-2")).expect("a name");
    assert_eq!(address(&made).chars().count(), 200);
    assert!(made
        .as_str()
        .ends_with(&format!("-{}", digest(&format!("{full}-2")))));
    assert_eq!(PlaceName::made("fix", made.as_str()), Ok(made));
    let lines = PlaceName::made("fix", "two\nlines").expect("a name");
    assert!(lines.as_str().starts_with("two-lines-"), "no branch");
    let spaced = PlaceName::made("fix", "two words").expect("a name");
    assert_eq!(spaced.as_str(), "two-words");
    // A person's place with a ticket's number in its name.
    let ticket = "Upgrade-the-parser-to-v2-0";
    let named = PlaceName::asked("--name", "change", ticket).expect("a name");
    let address = format!("place/change--{}/0a1b2c3d", named.as_str());
    assert!(Address::asked("an address", &address).is_ok());
    // A kind whose name leaves no room for one.
    for refused in [
        PlaceName::asked("--name", &long(175), "a"),
        PlaceName::made(&long(400), "a"),
    ] {
        assert!(refused.is_err_and(|why| why.contains("no room")));
    }
}

#[test]
fn an_id_is_whole_or_nothing_rests_on_it() {
    let full = long(64);
    assert_eq!(EntryId::id("the submit", &full).as_deref(), Ok(&*full));
    assert_eq!(
        EntryId::id("the submit", &long(65)),
        Err("the submit gave an id that has 65 characters, and it has at most 64".into())
    );
    assert!(RequestId::id("the submit", "").is_err());
}

#[test]
fn words_are_cleaned_and_cut_with_how_much_was_left_out() {
    let known = Known {
        place: Some("/places/fix--one".into()),
        secrets: vec!["hush".into()],
        ..Known::default()
    };
    assert_eq!(Words::of("", &known), None);
    assert_eq!(KeptWords::of("", &known), None);
    assert_eq!(Words::or_nothing("", &known).as_str(), "nothing was said");
    let plain = KeptWords::of("it is done", &known).expect("words");
    assert_eq!((plain.shown().as_str(), plain.file()), ("it is done", None));
    assert_eq!(plain.whole(), Some("it is done"));
    let said = "hush, /places/fix--one/a.rs and /etc/passwd";
    let words = KeptWords::of(said, &known).expect("words");
    assert_eq!(words.shown().as_str(), "<secret>, <place>/a.rs and <path>");
    assert_eq!(words.whole(), Some(said));
    assert_eq!(words.file(), Some(&*fingerprint(said)));

    let full = "é".repeat(8000);
    let words = KeptWords::of(&full, &known).expect("words");
    assert_eq!((words.shown().as_str(), words.file()), (&*full, None));
    for length in [8001, 10_000] {
        let past = "é".repeat(length);
        let words = KeptWords::of(&past, &known).expect("words");
        let shown = words.shown().as_str();
        assert!(shown.chars().count() <= 8000);
        let kept = shown.matches('é').count();
        let left = format!(" [{} characters left out]", length - kept);
        assert!(shown.ends_with(&left), "{left}");
        assert_eq!(words.whole(), Some(&*past));
    }
}

/// A person's words that are longer than their event holds say that they are
/// cut and where their whole stands.
#[test]
fn a_persons_words_say_where_their_whole_stands() {
    let known = Known::default();
    let full = "é".repeat(8000);
    let given = KeptWords::given(&full, &known).expect("words");
    assert_eq!((given.shown().as_str(), given.file()), (&*full, None));
    for length in [8001, 10_000] {
        let past = "é".repeat(length);
        let given = KeptWords::given(&past, &known).expect("words");
        let shown = given.shown().as_str();
        assert!(shown.chars().count() <= 8000);
        let kept = shown.matches('é').count();
        let left = format!(
            " [cut here, and whole in the file that `full_text_file` names: {} characters left out]",
            length - kept
        );
        assert!(shown.ends_with(&left), "{left}");
        assert_eq!(given.whole(), Some(&*past));
    }
}

/// Once the forms say that a person's words stand as they were given, a path
/// and what only looks like a secret stand in them, and a sure secret that was
/// taken before is out of the event and whole in its file.
#[test]
fn a_persons_words_stand_as_the_forms_say() {
    let known = Known {
        secrets: vec!["hush".into()],
        ..Known::default()
    };
    let alike = "3rd-Party-Logins2-And-TheRestOfThem99, in /etc/hosts";
    assert_eq!(standing(alike, &known, true), alike);
    assert_eq!(standing(alike, &known, false), "<secret>, in <path>");
    assert_eq!(standing("hush, now", &known, true), "<secret>, now");
}

/// Words with a file are the same where their wholes are, also where this
/// computer has only what their event held.
#[test]
fn words_with_a_file_are_compared_by_their_whole() {
    let known = Known::default();
    let past = "é".repeat(10_000);
    let one = KeptWords::of(&past, &known).expect("words");
    let other = KeptWords::of(&format!("{}!", &past[2..]), &known).expect("words");
    assert_eq!(one.shown(), other.shown(), "the event shows the same");
    assert_ne!(one, other);
    let event = v10::Text::from(&one);
    let held = KeptWords::held(&event.text, &event.full_text_file, None).expect("words");
    assert_eq!((&held, held.whole()), (&one, None));
    let read = KeptWords::held(&event.text, &event.full_text_file, Some(past.clone()));
    assert_eq!(read.expect("words").whole(), Some(&*past));
    let wrong = KeptWords::held(&event.text, &event.full_text_file, Some("other".into()));
    assert!(wrong.is_err(), "the text of another file");
    let unnamed = v10::FileOrNone(Some("../a file".into()));
    assert!(KeptWords::held(&event.text, &unnamed, None).is_err());
    let json = serde_json::to_string(&one).expect("JSON");
    assert_eq!(
        serde_json::from_str::<KeptWords>(&json).expect("words"),
        one
    );
}

#[test]
fn a_list_that_decides_is_whole_and_one_that_tells_keeps_the_first() {
    let most = FORMS.items;
    let whole = List::whole("--recipient", vec![1; most]).expect("a full list");
    assert!(whole.is_full());
    assert_eq!(
        List::whole("--recipient", vec![1; most + 1]),
        Err(format!(
            "--recipient has {} entries, and it has at most {most}",
            most + 1
        ))
    );
    assert!(List::read("the queue", vec![1; most]).is_ok());
    let unread = List::read("the queue", vec![1; most + 1]).expect_err("too many");
    assert!(
        unread.starts_with("the queue gave") && unread.contains("not read"),
        "{unread}"
    );
    let own = FORMS.repositories;
    assert!(own > most);
    assert!(List::repositories("repositories", vec![1; own]).is_ok());
    assert!(List::repositories("repositories", vec![1; own + 1]).is_err());
    let read = |count| serde_json::from_value::<List<i32>>(vec![1; count].into());
    assert!(read(most).is_ok() && read(most + 1).is_err());
    let told = List::first(0..most + 7);
    assert_eq!((told.len(), told[0], told.is_full()), (most, 0, true));
    assert!(!List::first(0..most - 1).is_full());
}

#[test]
fn numbers_and_times_stay_within_their_bounds() {
    const MOST: i64 = (1 << 53) - 1;
    assert_eq!(
        Priority::asked("--priority", (-MOST).into()).map(Priority::get),
        Ok(-MOST)
    );
    for n in [MOST + 1, -MOST - 1, i64::MAX, i64::MIN] {
        let refused = Priority::asked("--priority", n.into()).expect_err("past the bound");
        assert!(
            refused.contains("--priority") && refused.contains(&MOST.to_string()),
            "{refused}"
        );
    }
    assert!(Int::asked("a count", (-1).into()).is_err());
    assert_eq!(Int::told(i128::MAX).get(), MOST);
    assert_eq!(Int::told(-1).get(), 0);
    assert_eq!(
        Span::asked("keep_open", LONGEST_SPAN).map(Span::seconds),
        Ok(LONGEST_SPAN)
    );
    let refused = Span::asked("keep_open", LONGEST_SPAN + 1).expect_err("too long");
    assert!(
        refused.contains("keep_open") && refused.contains("365 days"),
        "{refused}"
    );
    let last = Time::told(Seconds::MAX);
    assert_eq!(v10::Time::from(last).0, "9999-12-31T23:59:59Z");
    let year = Span::asked("a span", LONGEST_SPAN).expect("a year");
    assert_eq!(last.after(year), last);
}

#[test]
fn what_is_read_back_is_held_to_the_form_too() {
    assert_eq!(serde_json::from_str::<Name>("\"a\"").expect("a name"), "a");
    assert!(serde_json::from_str::<Name>("\"/a\"").is_err());
    assert!(serde_json::from_str::<List<u8>>(&format!("{:?}", vec![0; 500])).is_ok());
    assert!(serde_json::from_str::<List<u8>>(&format!("{:?}", vec![0; 501])).is_err());
    assert!(serde_json::from_str::<Priority>("9007199254740992").is_err());
    assert!(serde_json::from_str::<Words>("\"see /home/someone/a.txt\"").is_err());
    assert!(serde_json::from_str::<Words>(&format!("{:?}", long(8001))).is_err());
    let held = Name::try_from(&v10::Name::from(Name::from("a")));
    assert_eq!(held.as_deref(), Ok("a"));
    for raw in [long(201), "/a".into(), "two\nlines".into()] {
        assert!(Name::try_from(&v10::Name(raw)).is_err());
    }
    // Words may be longer than a name and stand on several lines.
    for words in [long(201), "two\nlines".into()] {
        assert!(Words::try_from(&v10::Words(words)).is_ok());
    }
    // An event holds a longer path than one that comes in.
    let entry = long(400);
    assert!(ChartPath::asked("a stage", &entry).is_err());
    assert!(ChartPath::try_from(&v10::Stage(entry.clone())).is_ok());
    assert!(serde_json::from_str::<ChartPath>(&format!("{entry:?}")).is_ok());
    assert!(ChartPath::try_from(&v10::Stage(long(401))).is_err());
}

#[test]
#[should_panic(expected = "flume's own word")]
fn a_word_of_flumes_own_that_no_form_holds_is_a_fault() {
    let _ = Name::from("/a");
}

/// A slash in a name out of a repository is mostly no path of a computer, but
/// a path of one and a token are cleaned out of it.
#[test]
fn a_name_out_of_a_repository_keeps_its_slashes() {
    for check in ["//home/web:test", "/operations", "web:test"] {
        assert_eq!(CheckName::told(check).as_str(), check);
    }
    let branch = "fix/home/web";
    assert_eq!(
        Branch::asked("--base", branch).expect("a branch").as_str(),
        branch
    );
    assert_eq!(
        StepName::told("test rootfs/etc/passwd").as_str(),
        "test rootfs/etc/passwd"
    );
    let token = ["ghp_", "0123456789abcdefghijABCDEFGHIJ012345"].concat();
    for held in ["cat /home/someone/notes", &format!("login {token}")] {
        for told in [
            StepName::told(held).to_string(),
            CheckName::told(held).to_string(),
        ] {
            assert!(
                !told.contains("someone") && !told.contains(&token),
                "{told}"
            );
            assert_eq!(
                StepName::told(&told).as_str(),
                told,
                "one that it gave is unchanged"
            );
        }
    }
}
