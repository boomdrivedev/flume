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
    assert_eq!(KindName::FORM.most(), 300);
    assert_eq!(EntryId::FORM.most(), 64);
    assert_eq!(ChartPath::FORM.most(), PATH_IN_A_CHART);
    for (event, file) in v10::SCHEMA.files {
        let form: Value = serde_json::from_str(file).expect("a form");
        for (name, field) in form["properties"].as_object().expect("its fields") {
            if let Some(most) = field["maxItems"].as_u64() {
                assert_eq!(size(most), FORMS.items, "{event}.{name}");
            }
        }
    }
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
    // A long run of letters and digits is a secret in an address alone.
    let run = "aB3dE6gH9jK2mN5pQ8sT1vW4yZ7bC0eF";
    assert!(Name::asked("a name", run).is_ok());
    assert!(Address::asked("an address", run).is_err());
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
    assert_eq!(name, PlaceName::made("fix", &full));
    assert!(Address::asked("an address", &address(&name)).is_ok());
    assert_eq!(
        PlaceName::asked("--name", "fix", &long(most + 1)),
        Err(format!(
            "--name has {} characters, and it has at most {most}",
            most + 1
        ))
    );
    let made = PlaceName::made("fix", &format!("{full}-2"));
    assert_eq!(address(&made).chars().count(), 200);
    assert!(made
        .as_str()
        .ends_with(&format!("-{}", digest(&format!("{full}-2")))));
    assert_eq!(PlaceName::made("fix", made.as_str()), made);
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
    assert_eq!(Words::or_nothing("", &known).as_str(), "nothing was said");
    let plain = Words::of("it is done", &known).expect("words");
    assert_eq!((plain.as_str(), plain.differ()), ("it is done", false));
    let said = "hush, /places/fix--one/a.rs and /etc/passwd";
    let words = Words::of(said, &known).expect("words");
    assert_eq!(words.as_str(), "<secret>, <place>/a.rs and <path>");
    assert_eq!((words.whole(), words.differ()), (said, true));

    let full = "é".repeat(8000);
    let words = Words::of(&full, &known).expect("words");
    assert_eq!((words.as_str(), words.differ()), (&*full, false));
    let past = "é".repeat(10_000);
    let words = Words::of(&past, &known).expect("words");
    assert!(words.as_str().chars().count() <= 8000);
    let kept = words.as_str().matches('é').count();
    let left = format!(" [{} characters left out]", 10_000 - kept);
    assert!(words.as_str().ends_with(&left), "{left}");
    assert_eq!(words.whole(), past);
    let other = Words::of(&format!("{past}!"), &known).expect("words");
    assert_ne!(words, other, "words are compared by their whole");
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
    assert!(serde_json::from_str::<List<u8>>(&format!("{:?}", vec![0; 501])).is_err());
    assert!(serde_json::from_str::<Priority>("9007199254740992").is_err());
    let held = Name::from(&v10::Name::from(Name::from("a")));
    assert_eq!(held, "a");
}

#[test]
#[should_panic(expected = "flume's own word")]
fn a_word_of_flumes_own_that_no_form_holds_is_a_fault() {
    let _ = Name::from("/a");
}
