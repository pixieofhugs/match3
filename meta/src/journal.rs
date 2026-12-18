//! The daily question and the journal (PRODUCT.md section 4): one question a day about the real world,
//! answered for one seed, kept as pages, and now and then brought back up. The words live in assets/bumbleina.txt.
use crate::garden::{mix, Species};
use crate::xp;
use crate::Save;
use serde::{Deserialize, Serialize};

/// XP for answering the day's question (a level costs 75, a 25-minute focus pays 25).
pub const DAILY_XP: u32 = 10;
/// Bumbleina brings an old answer back up on about one day in this many.
const RECALL_EVERY: u64 = 7;
const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/// The question's day: the same 6am-to-6am local day as the bonus and play time.
pub use crate::today::day;

/// Bumbleina's lines, as templates for `copy::Bumbleina::fill`.
#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub struct Lines {
    pub asks: Vec<String>,
    pub thanks: Vec<String>,
    pub recalls: Vec<String>,
    /// Wants (#14), each holding `{plant}`.
    pub wants: Vec<String>,
    pub granted: Vec<String>,
    /// Dish wishes (#1488), each holding `{dish}`.
    pub dish_wants: Vec<String>,
    pub dish_granted: Vec<String>,
}

impl Lines {
    /// Reads the lines file (its header explains the format). An error names the line it found.
    pub fn parse(text: &str) -> Result<Lines, String> {
        let mut l = Lines::default();
        for (i, raw) in text.lines().enumerate() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let err = |why: &str| format!("line {}: {why}: {line}", i + 1);
            let (kind, words) = line.split_once(':').ok_or_else(|| err("expected \"kind: words\""))?;
            let words = words.trim();
            if words.is_empty() {
                return Err(err("nothing after the colon"));
            }
            let list = match kind.trim() {
                "ask" => &mut l.asks,
                "thanks" => &mut l.thanks,
                "recall" if words.contains("{answer}") => &mut l.recalls,
                "recall" => return Err(err("a recall line needs {answer}")),
                "want" if words.contains("{plant}") || words.contains("{plants}") => &mut l.wants,
                "want" => return Err(err("a want line needs {plant}")),
                "granted" => &mut l.granted,
                "dish_want" if words.contains("{dish}") => &mut l.dish_wants,
                "dish_want" => return Err(err("a dish_want line needs {dish}")),
                "dish_granted" => &mut l.dish_granted,
                _ => return Err(err("the kind must be ask, thanks, recall, want, granted, dish_want or dish_granted")),
            };
            list.push(words.to_string());
        }
        for (kind, list) in [("ask", &l.asks), ("thanks", &l.thanks), ("recall", &l.recalls), ("want", &l.wants), ("granted", &l.granted), ("dish_want", &l.dish_wants), ("dish_granted", &l.dish_granted)] {
            if list.is_empty() {
                return Err(format!("no {kind}: lines"));
            }
        }
        Ok(l)
    }
    /// `day`'s question: the asks in file order, then round again.
    pub fn ask(&self, day: u64) -> &str {
        &self.asks[(day % self.asks.len() as u64) as usize]
    }
    pub fn thanks(&self, day: u64) -> &str {
        &self.thanks[(mix(day) % self.thanks.len() as u64) as usize]
    }
    pub fn recall(&self, day: u64) -> &str {
        &self.recalls[(day % self.recalls.len() as u64) as usize]
    }
    /// How Bumbleina asks for `want`, still to be filled; each species keeps its own line.
    pub fn want(&self, want: Species) -> String {
        self.wants[want as usize % self.wants.len()].replace("{plants}", want.many()).replace("{plant}", want.name())
    }
    /// What she says when `want` is granted, still to be filled.
    pub fn granted(&self, want: Species) -> String {
        self.granted[want as usize % self.granted.len()].replace("{plants}", want.many()).replace("{plant}", want.name())
    }
    /// How she asks for the dish `d`, still to be filled.
    pub fn dish_want(&self, d: crate::kitchen::Dish) -> String {
        self.dish_wants[d as usize % self.dish_wants.len()].replace("{dish}", d.name())
    }
    /// What she says when the dish `d` is granted, still to be filled.
    pub fn dish_granted(&self, d: crate::kitchen::Dish) -> String {
        self.dish_granted[d as usize % self.dish_granted.len()].replace("{dish}", d.name())
    }
}

/// One answered question. `question` is kept as asked, so editing the lines file never rewrites old pages.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Page {
    pub day: u64,
    pub question: String,
    pub answer: String,
}

impl Page {
    /// The page's date, like "Dec 8" (days-from-civil, Howard Hinnant's algorithm).
    pub fn date(&self) -> String {
        let z = self.day + 719_468;
        let doe = z % 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let month = if mp < 10 { mp + 2 } else { mp - 10 };
        format!("{} {}", MONTHS[month as usize], doy - (153 * mp + 2) / 5 + 1)
    }
}

/// On about one day in `RECALL_EVERY` (picked by hashing the day), an earlier page to bring back up.
pub fn recall(pages: &[Page], day: u64) -> Option<&Page> {
    let old: Vec<&Page> = pages.iter().filter(|p| p.day < day).collect();
    let h = mix(day);
    (h.is_multiple_of(RECALL_EVERY) && !old.is_empty()).then(|| old[(h / RECALL_EVERY % old.len() as u64) as usize])
}

impl Save {
    /// `day`'s page, once its question is answered.
    pub fn page(&self, day: u64) -> Option<&Page> {
        self.journal.iter().find(|p| p.day == day)
    }
    /// Whether `day` can still be answered: later than the last page's, so not answered and not a clock set back.
    pub fn can_answer(&self, day: u64) -> bool {
        self.journal.last().is_none_or(|p| p.day < day)
    }
    /// Answers `day`'s question: keeps the page and pays `DAILY_XP` and one fixed seed (`answer_seed`).
    /// None, and nothing paid, for a blank answer, a day already answered, or a day before the last page's (a clock set back).
    pub fn answer(&mut self, lines: &Lines, day: u64, text: &str) -> Option<Species> {
        let answer = text.trim();
        if answer.is_empty() || !self.can_answer(day) {
            return None;
        }
        self.journal.push(Page { day, question: lines.ask(day).to_string(), answer: answer.to_string() });
        self.journal_draft.clear();
        let seed = self.answer_seed();
        self.garden.seeds.push(seed);
        xp::grant_xp(self, DAILY_XP);
        Some(seed)
    }
    /// The answer's gift, never rolled: of the species open at the player level, one missing from the herbarium,
    /// then the one with fewest seeds held; ties go to catalogue order.
    pub fn answer_seed(&self) -> Species {
        let g = &self.garden;
        let level = self.progress.level();
        let key = |s: &Species| (g.herbarium.contains(s), g.seeds.iter().filter(|&h| h == s).count());
        Species::ALL.into_iter().filter(|&s| xp::seed_open(s, level, self.caves_built())).min_by_key(key).unwrap_or(Species::Kale)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines() -> Lines {
        Lines::parse(include_str!("../../assets/bumbleina.txt")).unwrap()
    }

    #[test]
    fn the_shipped_lines_parse() {
        let l = lines();
        assert!(l.asks.len() >= 30, "{}", l.asks.len());
        assert!(!l.thanks.is_empty() && !l.recalls.is_empty());
        // every line fills cleanly for any Bumbleina: no brace left over but the recall's {answer}
        let me = crate::copy::Bumbleina::default();
        assert!(!l.wants.is_empty() && !l.granted.is_empty());
        assert_eq!(l.want(crate::garden::Species::BokChoy).matches("bok choy").count(), 1);
        for s in crate::garden::Species::ALL.into_iter().filter(|s| s.many() != s.name()) {
            assert!(l.want(s).contains(s.many()), "{}", l.want(s)); // a want reads the plural, never "grow strawberry"
        }
        let dishes = crate::kitchen::Dish::ALL.into_iter().flat_map(|d| [l.dish_want(d), l.dish_granted(d)]);
        let wants: Vec<String> = crate::garden::Species::ALL.iter().flat_map(|&s| [l.want(s), l.granted(s)]).chain(dishes).collect();
        for s in l.asks.iter().chain(&l.thanks).chain(&l.recalls).chain(&wants) {
            assert!(!me.fill(s).replace("{answer}", "").contains('{'), "{s}");
        }
        // the voice pass (#338): no gender or age except through templating
        for s in l.asks.iter().chain(&l.thanks).chain(&l.recalls).chain(&l.wants).chain(&l.granted).chain(&l.dish_wants).chain(&l.dish_granted) {
            assert!(crate::copy::fixed_words(s).is_empty(), "{s}");
        }
        // Main's wish note wraps a want to three short lines; the shipped wants were all this long or less
        for s in l.wants.iter().chain(&l.dish_wants) {
            assert!(s.replace("{plants}", "").replace("{plant}", "").replace("{dish}", "").chars().count() <= 22, "too long for the wish note: {s}");
        }
    }

    #[test]
    fn a_bad_line_names_its_line_number() {
        let ok = "ask: a\nthanks: b\nrecall: c {answer}\nwant: d {plant}\ngranted: e\ndish_want: f {dish}\ndish_granted: g\n";
        assert!(Lines::parse(ok).is_ok());
        assert!(Lines::parse(&format!("# hi\n\n{ok}what is this\n")).unwrap_err().starts_with("line 10: expected"));
        assert!(Lines::parse(&format!("{ok}wish: a moonbell\n")).unwrap_err().starts_with("line 8: the kind"));
        assert!(Lines::parse(&format!("{ok}ask:   \n")).unwrap_err().starts_with("line 8: nothing"));
        assert!(Lines::parse(&format!("recall: no answer here\n{ok}")).unwrap_err().starts_with("line 1: a recall"));
        assert_eq!(Lines::parse("ask: a\nthanks: b\n").unwrap_err(), "no recall: lines");
        assert!(Lines::parse(&format!("{ok}want: no plant\n")).unwrap_err().starts_with("line 8: a want"));
        assert_eq!(Lines::parse("ask: a\nthanks: b\nrecall: {answer}\nwant: {plant}\ndish_want: {dish}\ndish_granted: x\n").unwrap_err(), "no granted: lines");
    }

    #[test]
    fn the_day_starts_at_6am_local() {
        let t = 20_795 * 86_400; // midnight UTC, Dec 8 2026
        assert_eq!(day(t + 6 * 3600 - 1, 0), 20_794);
        assert_eq!(day(t + 6 * 3600, 0), 20_795);
        // 8am UTC is midnight in UTC-8, so still the day before there
        assert_eq!(day(t + 8 * 3600, -8 * 3600), 20_794);
        assert_eq!(day(t + 14 * 3600, -8 * 3600), 20_795);
    }

    #[test]
    fn one_question_a_day_and_answering_pays_exactly_one_seed() {
        let l = lines();
        let mut s = Save::new();
        assert_eq!(l.ask(20_795), l.ask(20_795));
        assert_ne!(l.ask(20_795), l.ask(20_796));
        assert_eq!(l.ask(20_795), l.ask(20_795 + l.asks.len() as u64), "every question before any repeats");
        assert_eq!(s.answer(&l, 20_795, "   "), None, "a blank answer pays nothing");
        let seed = s.answer(&l, 20_795, " the cat sat on my keyboard ").unwrap();
        assert_eq!(s.garden.seeds, vec![seed]);
        assert!(crate::xp::seed_open(seed, s.progress.level(), s.caves_built()), "a seed open at the player level");
        assert_eq!(s.page(20_795), Some(&Page { day: 20_795, question: l.ask(20_795).into(), answer: "the cat sat on my keyboard".into() }));
        assert_eq!(s.answer(&l, 20_795, "again"), None, "one answer a day");
        assert!(s.answer(&l, 20_796, "soup night").is_some());
        assert_eq!((s.garden.seeds.len(), s.journal.len()), (2, 2));
        assert_eq!(s.bank.moves, 0, "only a seed, never moves");
        // the same save state always gives the same seed
        assert_eq!(Save::new().answer(&l, 9, "x"), Some(seed));
        let back = Save::from_json(&s.to_json()).unwrap();
        assert_eq!(back.journal, s.journal);
    }

    #[test]
    fn an_answer_grants_daily_xp_once_a_day() {
        let l = lines();
        let mut s = Save::new();
        s.answer(&l, 5, "rain");
        assert_eq!(s.progress.xp, DAILY_XP);
        s.answer(&l, 5, "rain again");
        assert_eq!(s.progress.xp, DAILY_XP, "a second answer the same day pays nothing");
        s.answer(&l, 6, "sun");
        assert_eq!(s.progress.xp, 2 * DAILY_XP);
    }

    #[test]
    fn a_day_that_goes_back_cannot_answer_again() {
        let l = lines();
        let mut s = Save::new();
        assert!(s.answer(&l, 20_795, "rain").is_some());
        assert_eq!(s.answer(&l, 20_794, "west of the 6am line"), None);
        assert_eq!(s.journal.len(), 1);
        assert!(s.can_answer(20_796) && !s.can_answer(20_795) && !s.can_answer(20_794));
        assert!(Save::new().can_answer(0));
    }

    #[test]
    fn a_typed_draft_survives_a_save_and_clears_when_answered() {
        let mut s = Save::new();
        s.journal_draft = "half a thought".into();
        let mut back = Save::from_json(&s.to_json()).unwrap();
        assert_eq!(back.journal_draft, "half a thought");
        back.answer(&lines(), 20_795, "the whole thought");
        assert!(back.journal_draft.is_empty());
    }

    #[test]
    fn not_today_quiets_the_question_for_that_day_only() {
        let mut s = Save::new();
        let ask = |s: &Save, day| s.can_answer(day) && s.journal_declined != Some(day); // main.rs's `ask`
        assert!(ask(&s, 20_795));
        s.journal_declined = Some(20_795);
        assert!(!ask(&s, 20_795) && s.can_answer(20_795), "quiet today, but the page still opens");
        assert!(ask(&s, 20_796));
    }

    #[test]
    fn the_seed_is_fixed_and_steers_to_unseen_species() {
        let mut s = Save::new();
        let first = s.answer_seed();
        assert_eq!((0..5).map(|_| s.answer_seed()).collect::<Vec<_>>(), vec![first; 5], "no roll");
        s.garden.herbarium.push(first);
        let next = s.answer_seed();
        assert_ne!(next, first, "a species already in the herbarium waits");
        assert!(!s.garden.herbarium.contains(&next));
    }

    #[test]
    fn an_old_save_loads_with_an_empty_journal() {
        assert!(Save::from_json("{\"version\":1,\"bank\":{\"moves\":3}}").unwrap().journal.is_empty());
    }

    #[test]
    fn old_answers_come_back_about_once_a_week() {
        assert_eq!((0..100).find_map(|d| recall(&[], d)), None, "nothing to bring up yet");
        let pages: Vec<Page> = (0..10).map(|d| Page { day: d, question: "q".into(), answer: format!("a{d}") }).collect();
        let days: Vec<u64> = (10..710).filter(|&d| recall(&pages, d).is_some()).collect();
        assert!((70..=130).contains(&days.len()), "{}", days.len());
        assert_eq!(recall(&pages, days[0]), recall(&pages, days[0]), "the same day brings up the same page");
        // only earlier pages, never today's
        assert!((0..10).all(|d| recall(&pages, d).is_none_or(|p| p.day < d)));
        let picked: std::collections::HashSet<u64> = days.iter().map(|&d| recall(&pages, d).unwrap().day).collect();
        assert!(picked.len() >= 8, "it remembers more than one answer: {picked:?}");
    }

    #[test]
    fn pages_know_their_date() {
        let page = |day| Page { day, question: String::new(), answer: String::new() };
        assert_eq!(page(20_795).date(), "Dec 8");
        assert_eq!(page(19_782).date(), "Feb 29");
        assert_eq!(page(0).date(), "Jan 1");
    }
}
