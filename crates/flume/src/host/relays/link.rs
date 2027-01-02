//! The page's side of a relay, as the core's relay speaks with it
//! (a-relay-carries-a-persons-screen-and-keys-and-keeps-nothing): each line
//! of the core's sealed and sent, and each line of the page's opened and
//! given to the core as the person's input. It holds one screen at most,
//! the newest that the page has not been sent, so a slow page gets fewer
//! screens and never a queue. It writes nothing it carries, and nothing it
//! carries stands in a `Debug` or in an error.

use super::seal::{Opening, Sealing};
use super::{relay_frame, End, Now, Verdict};
use flume_core::{GivenLine, GivenRefused, RelayLine, RelayLink, RelayNext};
use flume_host_socket::v10;
use livestore_schema::Event as _;
use serde_json::Value;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};
use tokio::sync::mpsc::Sender;

/// The least time between two screens, ten a second at most, but for the
/// first that changes after the person's keys, which goes at once.
const BETWEEN: Duration = Duration::from_millis(100);

/// How soon after the person's keys the screen is read, and read again
/// until it changes, for [`KEYED_FOR`].
const AFTER_KEYS: Duration = Duration::from_millis(25);

/// How long the screen is read that often after the person's keys.
const KEYED_FOR: Duration = Duration::from_millis(500);

/// The longest wait of a relay with nothing to do: how soon it hears that
/// its time came or its member stands no more, and how often it reads the
/// screen, to hear that the terminal went, while the page has yet to draw
/// the last.
const AT_MOST: Duration = Duration::from_secs(1);

/// The most bytes of a line to the page.
const LINE_LIMIT: usize = 262_144;

/// What stands in place of a screen of more than [`LINE_LIMIT`] bytes.
const TOO_LARGE: &str = "the screen is larger than a relay carries";

/// One line of the page's, sealed.
pub(super) struct Line {
    pub number: i64,
    pub sealed: String,
}

/// The page's side of one relay.
pub(super) struct PageLink {
    pub relay: String,
    /// The frame of the relay's offer, which goes before its first line,
    /// once the core has read the terminal: a terminal that offers no relay
    /// is refused with no offer made.
    pub offer: Option<String>,
    pub frames: Sender<String>,
    pub lines: Receiver<Line>,
    pub sealing: Sealing,
    pub opening: Opening,
    pub now: Now,
    /// When the relay ends, in seconds since the epoch.
    pub ends_at: i64,
    /// Why the relay is to end, where it is.
    pub verdict: Verdict,
    pub pace: Pace,
}

/// What a relay holds to pace its screens.
#[derive(Default)]
pub(super) struct Pace {
    /// The newest screen, or read not answered, that has not gone.
    held: Option<RelayLine>,
    /// The number of the last screen, while the page has not drawn it.
    undrawn: Option<u64>,
    /// When the last screen went.
    went: Option<Instant>,
    /// When the person's last keys came, while no screen has gone since.
    keyed: Option<Instant>,
    /// When the core last read the screen.
    read: Option<Instant>,
}

impl Pace {
    /// Whether a screen can go at `now`: the page has drawn the last, and
    /// the last went [`BETWEEN`] ago or the person's keys came since.
    fn goes(&self, now: Instant) -> bool {
        self.undrawn.is_none() && (self.keyed.is_some() || now >= self.free_at(now))
    }

    /// When [`BETWEEN`] has passed since the last screen, `now` where none
    /// went.
    fn free_at(&self, now: Instant) -> Instant {
        self.went.map_or(now, |went| went + BETWEEN)
    }

    /// When the core reads the screen next, where its terminal states
    /// `every`.
    fn read_at(&self, now: Instant, every: Duration) -> Instant {
        let Some(read) = self.read else { return now };
        if self.undrawn.is_some() {
            return read + AT_MOST;
        }
        match self.keyed {
            Some(keyed) if now < keyed + KEYED_FOR => read + AFTER_KEYS,
            _ => (read + every.max(BETWEEN)).max(self.free_at(now)),
        }
    }

    /// The page has drawn each line up to `seen`, of the `sent` that went.
    /// The next screen is then read as soon as it can go.
    fn drew(&mut self, seen: u64, sent: u64) {
        if seen < sent && self.undrawn.is_some_and(|undrawn| undrawn <= seen) {
            self.undrawn = None;
            self.read = self.went;
        }
    }
}

/// The asks that the computer answers on a relay whose first line is `line`,
/// by the names that version 10's text gives them: of an ended place, which
/// has no terminal, what a start was given alone.
fn takes(line: &RelayLine) -> &'static [&'static str] {
    match line {
        RelayLine::Ended(_) => &["given"],
        _ => &["given", "size"],
    }
}

/// What goes in place of `line`, whose `size` in bytes is past
/// [`LINE_LIMIT`]: a start's texts are refused with where they stand whole.
fn too_large(line: &RelayLine, size: usize) -> RelayLine {
    let RelayLine::Given(GivenLine::Given(given)) = line else {
        return RelayLine::Unread(TOO_LARGE.into());
    };
    let (stage, start) = (&given.stage, given.start);
    RelayLine::Given(GivenLine::Refused(GivenRefused {
        stage: stage.clone(),
        start,
        refused: format!(
            "what it was given is {size} bytes, and a relay carries {LINE_LIMIT} at most: on its computer, `flume prompt {} {stage} --start {start}` gives it whole",
            given.place
        ),
    }))
}

/// What a line of the page's says beside the person's input.
fn seen(line: &str) -> Option<u64> {
    let line: Value = serde_json::from_str(line).ok()?;
    let line = line.as_object().filter(|line| line.len() == 1)?;
    line.get("seen")?.as_u64()
}

impl PageLink {
    /// `line` as it goes: the relay's first with `takes` beside it, the asks
    /// that the computer answers, so that a page asks only what it was told
    /// that the computer knows. An older page takes no notice of it.
    fn written(&self, line: &RelayLine) -> Option<Vec<u8>> {
        if self.sealing.next() > 0 {
            return serde_json::to_vec(line).ok();
        }
        let mut first = serde_json::to_value(line).ok()?;
        first
            .as_object_mut()?
            .insert("takes".into(), takes(line).into());
        serde_json::to_vec(&first).ok()
    }

    /// Sends `line` now; false where it cannot go.
    fn send(&mut self, line: &RelayLine) -> bool {
        let Some(mut written) = self.written(line) else {
            return false;
        };
        // The page draws a screen, and says that it has seen it.
        let mut drawn = matches!(line, RelayLine::Screen(_));
        if written.len() > LINE_LIMIT {
            drawn = false;
            let instead = too_large(line, written.len());
            written = self.written(&instead).unwrap_or_default();
        }
        let Some((number, sealed)) = self.sealing.seal(&written) else {
            return false;
        };
        let frame = relay_frame(
            v10::RelayScreen::NAME,
            &v10::RelayScreen {
                relay: v10::Relay(self.relay.clone()),
                number: v10::Number(i64::try_from(number).unwrap_or(i64::MAX)),
                sealed,
            },
        );
        if drawn {
            self.pace.undrawn = Some(number);
        }
        self.frames.blocking_send(frame).is_ok()
    }

    /// Sends the screen held, where it can go now; false where the
    /// connection is gone.
    fn flush(&mut self) -> bool {
        let now = Instant::now();
        if !self.pace.goes(now) {
            return true;
        }
        let Some(line) = self.pace.held.take() else {
            return true;
        };
        self.pace.went = Some(now);
        self.pace.keyed = None;
        self.send(&line)
    }

    /// The offer sent, where it has not gone yet.
    fn offered(&mut self) -> bool {
        match self.offer.take() {
            Some(offer) => self.frames.blocking_send(offer).is_ok(),
            None => true,
        }
    }
}

impl RelayLink for PageLink {
    /// A screen, or a read that was not answered, takes the place of the
    /// one held and goes once it can; an input not typed, and what a start
    /// was given or that the place has ended, go at once.
    fn give(&mut self, line: &RelayLine) -> bool {
        if !self.offered() {
            return false;
        }
        match line {
            RelayLine::Untyped(_) | RelayLine::Given(_) | RelayLine::Ended(_) => self.send(line),
            RelayLine::Screen(_) | RelayLine::Unread(_) => {
                self.pace.held = Some(line.clone());
                self.flush()
            }
        }
    }

    fn next(&mut self, every: Duration) -> RelayNext {
        // Its first read is behind it.
        self.pace.read.get_or_insert_with(Instant::now);
        loop {
            if (self.now)() >= self.ends_at {
                self.verdict.give(End::Time);
            }
            if self.verdict.given() {
                return RelayNext::Closed;
            }
            // Read before the screen held goes, so what goes is the newest.
            let now = Instant::now();
            let read_at = self.pace.read_at(now, every);
            if now >= read_at {
                self.pace.read = Some(now);
                return RelayNext::Tick;
            }
            if !self.flush() {
                return RelayNext::Closed;
            }
            let mut until = read_at.min(now + AT_MOST);
            if self.pace.held.is_some() && self.pace.undrawn.is_none() {
                until = until.min(self.pace.free_at(now));
            }
            let line = match self
                .lines
                .recv_timeout(until.saturating_duration_since(now))
            {
                Ok(line) => line,
                Err(RecvTimeoutError::Timeout) => continue,
                // The page left, or the connection is gone.
                Err(RecvTimeoutError::Disconnected) => return RelayNext::Closed,
            };
            let Some(opened) = self.opening.open(line.number, &line.sealed) else {
                self.verdict.give(End::Seal);
                return RelayNext::Closed;
            };
            // A line that is no UTF-8 is read as an empty one, which is no
            // input, so nothing that the person did not type is typed.
            let opened = std::str::from_utf8(&opened).unwrap_or_default();
            if let Some(seen) = seen(opened) {
                self.pace.drew(seen, self.sealing.next());
                continue;
            }
            match crate::commands::relay::said(opened) {
                Ok(next) => {
                    if matches!(next, RelayNext::Typed(_)) {
                        self.pace.keyed = Some(Instant::now());
                    }
                    return next;
                }
                Err(why) => {
                    if !self.give(&RelayLine::Untyped(why)) {
                        return RelayNext::Closed;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::seal::tests::{offer, vector};
    use super::super::seal::{Point, RelayKey};
    use super::*;
    use flume_core::{GivenAsked, SessionGiven, StartGiven};
    use flume_seams::{PlaceId, Typed};
    use std::sync::mpsc::{sync_channel, SyncSender};
    use std::sync::Arc;
    use tokio::sync::mpsc;

    /// A page at the other end of a link: its own two ways, made of the
    /// same keys with the computer's and the page's halves changed about.
    struct Page {
        frames: mpsc::Receiver<String>,
        lines: SyncSender<Line>,
        screens: crate::host::relays::seal::Opening,
        keys: crate::host::relays::seal::Sealing,
    }

    impl Page {
        /// The next frame, its name and its args.
        fn frame(&mut self) -> Option<(String, Value)> {
            let frame: Value = serde_json::from_str(&self.frames.try_recv().ok()?).unwrap();
            let name = frame["name"].as_str().unwrap().to_string();
            flume_host_socket::check(&name, &frame["args"])
                .unwrap_or_else(|refused| panic!("{refused}"));
            Some((name, frame["args"].clone()))
        }

        /// The next line, opened.
        fn line(&mut self) -> Option<Value> {
            let (name, args) = self.frame()?;
            assert_eq!(name, "v10.RelayScreen");
            let line = self
                .screens
                .open(args["number"].as_i64()?, args["sealed"].as_str()?)
                .expect("the line opens");
            Some(serde_json::from_slice(&line).unwrap())
        }

        fn say(&mut self, line: &str) {
            let (number, sealed) = self.keys.seal(line.as_bytes()).unwrap();
            let number = number as i64;
            self.lines.send(Line { number, sealed }).unwrap();
        }
    }

    /// A link that ends at `ends_at` by a clock that stands at 100, and its
    /// page.
    fn linked(ends_at: i64) -> (PageLink, Page) {
        let (computer, browser) = (RelayKey::make().unwrap(), RelayKey::make().unwrap());
        let (computers, browsers): (Point, Point) = (computer.public(), browser.public());
        let mut offer = offer(&vector());
        offer.key = browsers;
        offer.computers = computers;
        let context = offer.context(&[7; 32]);
        let (sealing, opening) = computer.agree(&browsers, &context).unwrap();
        let (screens, keys) = browser.agree(&computers, &context).unwrap();
        let (frames, sent) = mpsc::channel(64);
        let (lines, given) = sync_channel(64);
        let link = PageLink {
            relay: offer.relay.clone(),
            offer: None,
            frames,
            lines: given,
            sealing,
            opening,
            now: Arc::new(|| 100),
            ends_at,
            verdict: Verdict::default(),
            pace: Pace::default(),
        };
        let page = Page {
            frames: sent,
            lines,
            // The page opens what the computer seals, and seals what it
            // opens.
            screens: screens.turned(),
            keys: keys.turned(),
        };
        (link, page)
    }

    fn screen(text: &str) -> RelayLine {
        RelayLine::Screen(text.into())
    }

    const EVERY: Duration = Duration::from_millis(1);

    /// The next screen goes only once the page drew the last, and then the
    /// newest alone.
    #[test]
    fn a_page_that_has_not_drawn_the_last_screen_gets_the_newest_alone() {
        let (mut link, mut page) = linked(1000);
        for text in ["one", "two", "three"] {
            assert!(link.give(&screen(text)));
        }
        assert_eq!(page.line().unwrap()["screen"], "one");
        assert!(page.frame().is_none(), "a screen went before it was seen");
        page.say(r#"{"seen":0}"#);
        assert_eq!(link.next(EVERY), RelayNext::Tick);
        assert!(page.frame().is_none(), "the screen is read again first");
        assert!(link.flush());
        assert_eq!(page.line().unwrap()["screen"], "three");
        assert!(page.frame().is_none());
    }

    /// A line that the page never was sent draws nothing, so no page gets
    /// screens ahead of what it draws.
    #[test]
    fn a_line_not_sent_is_not_seen() {
        let (mut link, mut page) = linked(1000);
        assert!(link.give(&screen("one")) && link.give(&screen("two")));
        page.line().unwrap();
        page.say(r#"{"seen":7}"#);
        page.say(r#"{"text":"x"}"#);
        assert_eq!(link.next(EVERY), RelayNext::Typed(Typed::Text("x".into())));
        assert!(link.flush());
        assert!(page.frame().is_none());
    }

    /// Screens go ten a second at most, but the first after the person's
    /// keys at once; read on the pace itself, with no clock waited on.
    #[test]
    fn the_first_screen_after_keys_goes_at_once() {
        let now = Instant::now();
        let mut pace = Pace {
            went: Some(now),
            read: Some(now),
            ..Pace::default()
        };
        assert!(!pace.goes(now + BETWEEN / 2));
        assert!(pace.goes(now + BETWEEN));
        assert_eq!(pace.read_at(now, EVERY), now + BETWEEN);
        pace.keyed = Some(now);
        assert!(pace.goes(now + BETWEEN / 2));
        assert_eq!(pace.read_at(now, EVERY), now + AFTER_KEYS);
        let later = now + KEYED_FOR;
        assert_eq!(pace.read_at(later, EVERY), now + BETWEEN);
        pace.undrawn = Some(0);
        assert!(!pace.goes(later), "the page has not drawn the last");
        assert_eq!(pace.read_at(later, EVERY), now + AT_MOST);
    }

    /// The person's text and keys come as typed, and a line that is neither
    /// is said back as not typed, the relay going on.
    #[test]
    fn a_pages_lines_are_the_persons_input() {
        let (mut link, mut page) = linked(1000);
        page.say(r#"{"keys":["hyper+x"]}"#);
        page.say(r#"{"text":"main"}"#);
        page.say(r#"{"keys":["enter"]}"#);
        let mut typed = vec![];
        while typed.len() < 2 {
            match link.next(Duration::from_secs(1)) {
                RelayNext::Typed(input) => typed.push(input),
                RelayNext::Tick => {}
                other => panic!("{other:?}"),
            }
        }
        assert_eq!(
            typed,
            [
                Typed::Text("main".into()),
                Typed::Keys(vec!["enter".parse().unwrap()])
            ]
        );
        let untyped = page.line().unwrap();
        assert!(
            untyped["untyped"]
                .as_str()
                .is_some_and(|why| why.starts_with("hyper+x is no key flume names")),
            "{untyped}"
        );
    }

    /// A line that is no UTF-8 is said back as not typed, with nothing in
    /// its place, and the relay goes on.
    #[test]
    fn a_line_that_is_no_utf_8_is_not_typed() {
        let (mut link, mut page) = linked(1000);
        let (number, sealed) = page.keys.seal(b"{\"text\":\"\xff\"}").unwrap();
        let number = number as i64;
        page.lines.send(Line { number, sealed }).unwrap();
        page.say(r#"{"text":"main"}"#);
        let typed = loop {
            match link.next(Duration::from_secs(1)) {
                RelayNext::Tick => {}
                next => break next,
            }
        };
        assert_eq!(typed, RelayNext::Typed(Typed::Text("main".into())));
        assert!(page.line().unwrap()["untyped"].is_string());
    }

    /// Each end of a relay gives its own reason, and a page that left gives
    /// none.
    #[test]
    fn a_relays_end_says_why() {
        let (mut link, mut page) = linked(1000);
        page.say(r#"{"text":"a"}"#);
        page.keys.seal(b"a line that never comes").unwrap();
        page.say(r#"{"text":"b"}"#);
        assert_eq!(link.next(EVERY), RelayNext::Typed(Typed::Text("a".into())));
        let end = loop {
            match link.next(EVERY) {
                RelayNext::Tick => {}
                end => break end,
            }
        };
        assert_eq!(end, RelayNext::Closed);
        assert_eq!(link.verdict.reason(), Some(End::Seal));

        let (mut link, _page) = linked(100);
        assert_eq!(link.next(EVERY), RelayNext::Closed);
        assert_eq!(link.verdict.reason(), Some(End::Time));

        let (mut link, page) = linked(1000);
        drop(page);
        while link.next(EVERY) != RelayNext::Closed {}
        assert!(link.verdict.reason().is_none());
    }

    /// A screen past the form's limit is given as unread, and the relay
    /// goes on.
    #[test]
    fn a_screen_too_large_is_unread() {
        let (mut link, mut page) = linked(1000);
        assert!(link.give(&screen(&"x".repeat(LINE_LIMIT))));
        assert_eq!(page.line().unwrap()["unread"], TOO_LARGE);
        assert!(link.give(&RelayLine::Untyped("no".into())));
        assert_eq!(page.line().unwrap()["untyped"], "no");
    }

    /// A page asks for a start's texts and gets them at once, whether or not
    /// it has drawn the last screen; texts past the limit are refused with
    /// their size and the command that gives them.
    #[test]
    fn a_start_goes_to_the_page_that_asked_for_it() {
        let (mut link, mut page) = linked(1000);
        assert!(link.give(&screen("one")));
        assert_eq!(page.line().unwrap()["screen"], "one");
        page.say(r#"{"given":{"stage":"code","start":2}}"#);
        let asked = GivenAsked {
            stage: "code".into(),
            start: 2,
        };
        assert_eq!(link.next(Duration::from_secs(1)), RelayNext::Given(asked));
        let given = |text: String| {
            RelayLine::Given(GivenLine::Given(StartGiven {
                place: PlaceId::new("/r/places/fix--one"),
                stage: "code".into(),
                start: 2,
                secrets_hidden: false,
                sessions: vec![SessionGiven {
                    resume: 0,
                    started_at: 0,
                    standing: None,
                    standing_not_kept: false,
                    text,
                    parts: vec![],
                    sent_at: None,
                }],
                messages: vec![],
            }))
        };
        assert!(link.give(&given("Mend it.".into())));
        let line = page.line().unwrap();
        assert_eq!(line["given"]["sessions"][0]["text"], "Mend it.");
        assert!(link.give(&given("x".repeat(LINE_LIMIT))));
        let line = page.line().unwrap();
        assert_eq!(line["given"]["start"], 2);
        let refused = line["given"]["refused"].as_str().unwrap();
        assert!(
            refused.contains("`flume prompt /r/places/fix--one code --start 2`"),
            "{refused}"
        );
    }

    /// The first line alone says what the computer takes, whatever its kind:
    /// a screen, one too large, and the line of an ended place, which has no
    /// size to give.
    #[test]
    fn the_first_line_says_what_the_computer_takes() {
        for (first, takes) in [
            (screen("one"), serde_json::json!(["given", "size"])),
            (
                screen(&"x".repeat(LINE_LIMIT)),
                serde_json::json!(["given", "size"]),
            ),
            (
                RelayLine::Ended("over".into()),
                serde_json::json!(["given"]),
            ),
        ] {
            let (mut link, mut page) = linked(1000);
            assert!(link.give(&first));
            assert_eq!(page.line().unwrap()["takes"], takes);
            assert!(link.give(&RelayLine::Untyped("no".into())));
            assert!(page.line().unwrap().get("takes").is_none());
        }
    }

    /// The offer goes before the first line, once.
    #[test]
    fn the_offer_goes_before_the_first_line() {
        let (mut link, mut page) = linked(1000);
        link.offer = Some("the offer".into());
        assert!(link.give(&screen("one")));
        assert_eq!(page.frames.try_recv().unwrap(), "the offer");
        assert_eq!(page.line().unwrap()["screen"], "one");
        assert!(page.frame().is_none());
    }
}
