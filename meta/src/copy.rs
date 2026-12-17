//! Copy templates: every line of text about Bumbleina is written once with placeholders and filled per player.
//!
//! Syntax (case of the first letter carries over, so `{They}` gives "She"/"He"/"They"):
//! - `{name}`, `{title}`, `{they}`, `{them}`, `{their}`
//! - `{singular|plural}` picks a verb form: the first for she/he/xe-style pronouns, the second for plural ones
//!   (they/them, or a custom set marked plural). `{They} {is|are} here` -> "She is here" / "They are here".
//!   `{They} like{s|}` -> "She likes" / "They like".
//! - A `{title}` that is empty (title "none") also eats one adjacent space: "{title} {name}" -> "Mina".
//! - Unknown or unclosed braces are left as written.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Title {
    Princess,
    Prince,
    Royal,
    None,
}

impl Title {
    fn word(self) -> &'static str {
        match self {
            Title::Princess => "Princess",
            Title::Prince => "Prince",
            Title::Royal => "Royal",
            Title::None => "",
        }
    }
    /// The pronouns this title sets (#809): the title is the pronoun picker.
    pub fn pronouns(self) -> Pronouns {
        match self {
            Title::Princess => Pronouns::she_her(),
            Title::Prince => Pronouns::he_him(),
            Title::Royal | Title::None => Pronouns::they_them(),
        }
    }
}

/// The subject/object/possessive forms, and whether verbs take the plural form ("they are").
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Pronouns {
    pub they: String,
    pub them: String,
    pub their: String,
    pub plural: bool,
}

impl Pronouns {
    pub fn custom(they: &str, them: &str, their: &str, plural: bool) -> Pronouns {
        Pronouns {
            they: they.into(),
            them: them.into(),
            their: their.into(),
            plural,
        }
    }
    pub fn she_her() -> Pronouns {
        Pronouns::custom("she", "her", "her", false)
    }
    pub fn he_him() -> Pronouns {
        Pronouns::custom("he", "him", "his", false)
    }
    pub fn they_them() -> Pronouns {
        Pronouns::custom("they", "them", "their", true)
    }
}

/// Bumbleina as the player made her. Any outfit goes with any pronouns.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Bumbleina {
    pub name: String,
    pub pronouns: Pronouns,
    pub title: Title,
    /// 0..=2
    pub hairstyle: u8, // unused since the hair picker went (#263); kept so old saves load
    /// 0..=2
    pub outfit: u8,
    /// Her handwriting, 0..=2 (#647): Schoolbell, Hi Melody, Gochi Hand.
    #[serde(default)]
    pub hand: u8,
    /// The outfit she wears, 0..=2 (star dress, overalls, prince coat), changed in the wardrobe (#851) and never by
    /// her pronouns. None on a save from before the shop (#913) until the wardrobe changes it: she wears her title's outfit. A new save sets it at first meet.
    #[serde(default)]
    pub worn: Option<u8>,
}

/// Create's starting choices.
impl Default for Bumbleina {
    fn default() -> Bumbleina {
        Bumbleina {
            name: "Bumbleina".into(),
            pronouns: Pronouns::she_her(),
            title: Title::Princess,
            hairstyle: 0,
            outfit: 0,
            hand: 0,
            worn: None,
        }
    }
}

fn capitalise(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|f| f.to_uppercase().chain(c).collect())
        .unwrap_or_default()
}

impl Bumbleina {
    /// Trims every typed field; a blank one becomes Bumbleina / they / them / their.
    pub fn cleaned(&self) -> Bumbleina {
        let f = |s: &str, blank: &str| match s.trim() {
            "" => blank.to_string(),
            t => t.to_string(),
        };
        let p = &self.pronouns;
        let blank = [&p.they, &p.them, &p.their].iter().all(|s| s.trim().is_empty());
        Bumbleina {
            name: f(&self.name, "Bumbleina"),
            pronouns: Pronouns::custom(&f(&p.they, "they"), &f(&p.them, "them"), &f(&p.their, "their"), p.plural || blank), // all blank reads as they/them: "they are"
            ..self.clone()
        }
    }

    /// Fills the placeholders in `template` (syntax at the top of this module).
    pub fn fill(&self, template: &str) -> String {
        let mut out = String::with_capacity(template.len());
        let mut rest = template;
        while let Some(open) = rest.find('{') {
            out.push_str(&rest[..open]);
            let after = &rest[open + 1..];
            let Some(close) = after.find('}') else {
                out.push_str(&rest[open..]);
                return out;
            };
            let token = &after[..close];
            if token.contains('{') {
                // A stray `{`: keep it as text and look again from the next character.
                out.push('{');
                rest = after;
                continue;
            }
            rest = &after[close + 1..];
            let lower = token.to_lowercase();
            let value = match lower.as_str() {
                "name" => self.name.clone(),
                "title" => self.title.word().to_string(),
                "they" => self.pronouns.they.clone(),
                "them" => self.pronouns.them.clone(),
                "their" => self.pronouns.their.clone(),
                _ => match token.split_once('|') {
                    Some((one, many)) => {
                        (if self.pronouns.plural { many } else { one }).to_string()
                    }
                    None => {
                        out.push('{');
                        out.push_str(token);
                        out.push('}');
                        continue;
                    }
                },
            };
            if value.is_empty() && lower == "title" {
                // A missing title takes one neighbouring space with it.
                if let Some(r) = rest.strip_prefix(' ') {
                    rest = r;
                } else if out.ends_with(' ') {
                    out.pop();
                }
                continue;
            }
            let upper = token.chars().next().is_some_and(|c| c.is_uppercase());
            out.push_str(&if upper { capitalise(&value) } else { value });
        }
        out.push_str(rest);
        out
    }
}


/// What she says when the player taps her on Main (#234): short, in her voice, two lines of bubble at most.
pub const POKES: [&str; 9] = [
    "the moonflowers say hi ✨",
    "oh! hello, star-friend",
    "{Title} {name}, reporting for duty ✨",
    "psst... the sprouts grew a smidge!",
    "i was counting stars!",
    "i saved you a wishing star ✨",
    "one sigil at a time, we've got this",
    "shall we grow something?",
    "i watered the sprouts today!",
];

/// What she says when tapped on FocusSetup (#338): focus and encouragement, never the garden.
pub const FOCUS_POKES: [&str; 8] = [
    "let's grow some star magic ✨",
    "i'll sit right here with you",
    "every minute becomes magic ✨",
    "any length is a good spell!",
    "deep breath in... and out",
    "you've got this, star-friend",
    "i'll keep the time safe ✨",
    "even a short spell counts!",
];

/// Words that would give her a fixed gender or age; her lines say these only through `{they}`/`{title}` (#338).
const FIXED_WORDS: [&str; 30] = [
    "she", "he", "her", "him", "his", "hers", "herself", "himself", "girl", "boy", "lady", "man", "woman", "princess", "prince", "queen", "king",
    "sister", "brother", "daughter", "son", "mother", "father", "mom", "dad", "child", "kid", "baby", "teen", "old",
];

/// The fixed-gender or fixed-age words in `line` outside its `{..}` templating.
pub fn fixed_words(line: &str) -> Vec<String> {
    let mut bare = String::new();
    let mut depth = 0;
    for c in line.chars() {
        match c {
            '{' => depth += 1,
            '}' => depth -= 1,
            _ if depth == 0 => bare.push(c),
            _ => {}
        }
    }
    bare.split(|c: char| !c.is_alphanumeric()).map(str::to_lowercase).filter(|w| FIXED_WORDS.contains(&w.as_str())).collect()
}

/// What she says when tapped on Reunion, welcoming the player back (#470).
pub const REUNION_POKES: [&str; 5] = ["i'm so happy you're here! ✨", "you're back! the stars waited", "welcome home, star-friend", "i kept your spot warm ✨", "i'm so glad you came back"];

/// What she says when a wake (#1132) is introduced. Moon and Journal say nothing: the new thing speaks for itself.
pub mod wake {
    pub const GARDEN: &str = "i found seeds while we played!";
    /// The first Garden visit's one caption (#1431), tying the loss to the seed the ghost hand plants.
    pub const GARDEN_INTRO: &str = "grow something to help the next spell";
    pub const HOUSE: &str = "come eat with me! ✨";
    pub const CAVES: &str = "the caves are glowing!";
    pub const WARD: &str = "want me to guard you from other apps?";
    pub const CHARMS: &str = "your charms live here now ✨";
    /// A silent place's one line on its first Isle visit (#1615, #1633).
    pub const STUDY: &str = "ooh, a study! we can learn new places here ✨";
    pub const CART: &str = "a moth with a cart! she sells pretty things";
    pub const TABLE: &str = "a tea table, for feeding me ✨";
    pub const RECORDS: &str = "our records live here ✨";
    pub const WARDROBE: &str = "my wardrobe!! dress me?";
}

/// The shelf sheet's lines (#1304).
pub mod shelf {
    pub const PLENTY: &str = "4 is plenty! ✨";
    pub const HABIT: &str = "that one's a habit now~";
}

/// First launch's story (#603), beat by beat. Draft: Molly's copy pass changes it here.
pub mod onboard {
    pub const KINGDOM: &str = "t h e   c l o u d   k i n g d o m";
    pub const GAME: [&str; 2] = ["starshine", "sigils"];
    pub const SKY: [&str; 2] = ["a star is falling...", "catch it"];
    pub const FALL: [&str; 2] = ["it's warm... something's inside", "tap to help it out"];
    pub const HATCH: [&str; 2] = ["oh! hello...", "where am i?"];
    pub const NAME: [&str; 2] = ["i fell from so far...", "what's my name?"];
    pub const NAME_TAG: &str = "my name is";
    pub const NAME_HINT: &str = "keep it, or write your own";
    pub const NAME_OK: &str = "that's me!";
    /// The cloud on Who, live as the tags change.
    pub const WHO: &str = "{title} {name}!";
    pub const TITLE_ASK: &str = "what's my title?";
    /// Princess, Prince, Royal, None, in `Title` order.
    pub const TITLES: [&str; 4] = ["princess", "prince", "royal", "none"];
    pub const BREATHE: [&str; 2] = ["my star magic is so low...", "help me gather some?"];
    pub const IN_OUT: [&str; 2] = ["breathe in...", "and out"];
    pub const HOLD: &str = "hold the orb";
    pub const CAST: [&str; 2] = ["we did it! when you", "focus, i gather starlight"];
    pub const MOVES: &str = "moves";
    /// Cast on an old save whose gift was paid long ago.
    pub const WAITING: [&str; 2] = ["your moves", "are waiting"];
    pub const GO: &str = "cast our first spell";
    pub const LOOP: [&str; 3] = ["match to cast", "focus refills moves", "phone down, stretch"];
}

/// What she says when tapped on first launch's Cast, over the gift (#470).
pub const GIFT_POKES: [&str; 5] = ["it's all yours, go on! ✨", "i saved every move for you", "every focused minute turns into moves ✨", "ready when you are, star-friend", "that's a whole spell of moves!"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gift_pokes_name_no_pay_rate() {
        // the hidden pay trial (#906) varies the rate, so no poke may promise one (#1357)
        assert!(GIFT_POKES.iter().all(|l| !l.contains("one move")));
    }

    #[test]
    fn each_title_sets_its_pronouns() {
        let got = [Title::Princess, Title::Prince, Title::Royal, Title::None].map(Title::pronouns);
        assert_eq!(got, [Pronouns::she_her(), Pronouns::he_him(), Pronouns::they_them(), Pronouns::they_them()]);
    }

    fn mina(pronouns: Pronouns, title: Title) -> Bumbleina {
        Bumbleina {
            name: "Mina".into(),
            pronouns,
            title,
            hairstyle: 0,
            outfit: 2,
            hand: 0,
            worn: None,
        }
    }

    #[test]
    fn reunion_gift_line_follows_return_due() {
        assert!(crate::reunion::reunion_gift_line(true).contains("next full focus"));
        assert!(crate::reunion::reunion_gift_line(false).contains(crate::reunion::GIFT_PAID));
    }

    #[test]
    fn cleaned_trims_and_fills_blanks() {
        let mut b = mina(Pronouns::custom("", " ze ", "", false), Title::None);
        b.name = " Mina ".into();
        let c = b.cleaned();
        assert_eq!(c.name, "Mina");
        assert_eq!(c.fill("{they}/{them}/{their}"), "they/ze/their");
        b.name = "  ".into();
        assert_eq!(b.cleaned().name, "Bumbleina");
        assert!(!c.pronouns.plural); // a typed set keeps its number
        b.pronouns = Pronouns::custom(" ", "", "", false);
        let c = b.cleaned();
        assert!(c.pronouns.plural);
        assert_eq!(c.fill("{they} {is|are}"), "they are");
    }
    const LINE: &str = "{Title} {name} says {they} {is|are} happy; {They} like{s|} {their} stars and I hug {them}.";

    #[test]
    fn presets() {
        assert_eq!(
            mina(Pronouns::she_her(), Title::Princess).fill(LINE),
            "Princess Mina says she is happy; She likes her stars and I hug her."
        );
        assert_eq!(
            mina(Pronouns::he_him(), Title::Prince).fill(LINE),
            "Prince Mina says he is happy; He likes his stars and I hug him."
        );
        assert_eq!(
            mina(Pronouns::they_them(), Title::Royal).fill(LINE),
            "Royal Mina says they are happy; They like their stars and I hug them."
        );
    }

    #[test]
    fn custom_set_singular_and_plural() {
        let xe = mina(Pronouns::custom("xe", "xem", "xyr", false), Title::Royal);
        assert_eq!(
            xe.fill("{They} {is|are} here; {their} star, {them}."),
            "Xe is here; xyr star, xem."
        );
        let plural = mina(Pronouns::custom("ze", "zir", "zirs", true), Title::Royal);
        assert_eq!(plural.fill("{they} {is|are} here"), "ze are here");
    }

    #[test]
    fn title_none_leaves_no_gap() {
        let m = mina(Pronouns::she_her(), Title::None);
        assert_eq!(m.fill("{title} {name} waves"), "Mina waves");
        assert_eq!(m.fill("Hello, {title}"), "Hello,");
        assert_eq!(m.fill("Hi {title}, {name}"), "Hi, Mina");
    }

    #[test]
    fn odd_braces_stay() {
        let m = mina(Pronouns::she_her(), Title::None);
        assert_eq!(m.fill("{what} and {name"), "{what} and {name");
        assert_eq!(m.fill("Hi { there, {name}"), "Hi { there, Mina");
        assert_eq!(m.fill("{ {a|b} {Is|Are}"), "{ a Is");
        assert_eq!(m.fill(""), "");
        assert_eq!(m.fill("{}"), "{}");
        assert_eq!(m.fill("a  {title}  b"), "a   b"); // takes one space, not both
        assert_eq!(
            mina(Pronouns::they_them(), Title::None).fill("{Is|Are} here"),
            "Are here"
        );
    }

    #[test]
    fn pokes_fill_for_every_pronoun_and_title() {
        let sets = [Pronouns::she_her(), Pronouns::he_him(), Pronouns::they_them(), Pronouns::custom("xe", "xem", "xyr", false), Pronouns::custom("ze", "zir", "zirs", true)];
        for p in sets {
            for t in [Title::Princess, Title::Prince, Title::Royal, Title::None] {
                let m = mina(p.clone(), t);
                for line in POKES.iter().chain(&FOCUS_POKES).chain(&REUNION_POKES).chain(&GIFT_POKES) {
                    let out = m.fill(line);
                    assert!(!out.is_empty() && !out.contains(['{', '}', '|']) && !out.starts_with(' ') && !out.contains("  "), "{out:?}");
                    assert!(out.chars().count() <= 40, "too long for a bubble: {out:?}");
                }
            }
        }
        assert_eq!(mina(Pronouns::she_her(), Title::Princess).fill(POKES[2]), "Princess Mina, reporting for duty ✨");
        assert_eq!(mina(Pronouns::they_them(), Title::None).fill(POKES[2]), "Mina, reporting for duty ✨");
    }

    #[test]
    fn pokes_name_no_gender_or_age() {
        for line in POKES.iter().chain(&FOCUS_POKES).chain(&REUNION_POKES).chain(&GIFT_POKES) {
            assert!(fixed_words(line).is_empty(), "{line:?}");
        }
        assert_eq!(fixed_words("{They} said she was a star child"), ["she", "child"]);
        assert!(fixed_words("{Title} {name} and {their} kingdom").is_empty());
    }
}
