//! Focus minutes are the one clock (#443): a `Brew` fills on the paid focus minutes of settled sessions, nothing else.
//! No wall time is read, so a finished brew never expires. Kitchen burners, Barn animals and crystals will hold these.
use serde::{Deserialize, Serialize};

/// What a brew makes, as the consumer's own item id (dishes, eggs, charge). Opaque here.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Output(pub u32);

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Brew {
    pub needs_min: u32,
    pub done_min: u32,
    pub what: Output,
}

impl Brew {
    pub fn new(needs_min: u32, what: Output) -> Brew {
        Brew { needs_min, done_min: 0, what }
    }
    pub fn is_done(&self) -> bool {
        self.done_min >= self.needs_min
    }
}

/// Default basket size until a consumer sets its own.
pub const BASKET_CAP: usize = 4;

/// The running brews and the basket their finished output waits in. Old saves have neither.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Brews {
    pub running: Vec<Brew>,
    pub basket: Vec<Output>,
    /// Not saved: a Kitchen or Barn that changes `BASKET_CAP` reaches old saves too.
    #[serde(skip)]
    pub basket_cap: usize,
}

impl Default for Brews {
    fn default() -> Brews {
        Brews { running: vec![], basket: vec![], basket_cap: BASKET_CAP }
    }
}

impl Brews {
    pub fn start(&mut self, b: Brew) {
        self.running.push(b);
        self.flush(); // a zero-minute brew is done at once
    }
    /// Credits a settled session's paid minutes to every running brew; the finished move into the basket.
    pub fn credit(&mut self, min: u32) {
        for b in &mut self.running {
            b.done_min = b.done_min.saturating_add(min).min(b.needs_min);
        }
        self.flush();
    }
    /// Takes the oldest item out of the basket; a finished brew held back for lack of room then moves in.
    pub fn collect(&mut self) -> Option<Output> {
        let out = (!self.basket.is_empty()).then(|| self.basket.remove(0));
        self.flush();
        out
    }
    /// A full basket holds finished brews in their slots, still done, until there is room.
    fn flush(&mut self) {
        while self.basket.len() < self.basket_cap {
            let Some(i) = self.running.iter().position(Brew::is_done) else { return };
            self.basket.push(self.running.remove(i).what);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_20_minute_dish_finishes_after_two_10_minute_sessions() {
        let mut b = Brews::default();
        b.start(Brew::new(20, Output(1)));
        b.credit(10);
        assert!(b.basket.is_empty());
        assert_eq!(b.running[0].done_min, 10);
        b.credit(10);
        assert_eq!((b.basket.len(), b.running.len()), (1, 0));
    }

    #[test]
    fn a_full_basket_holds_a_finished_brew_until_collected() {
        let mut b = Brews { basket_cap: 1, ..Default::default() };
        b.start(Brew::new(5, Output(1)));
        b.start(Brew::new(5, Output(2)));
        b.credit(50);
        assert_eq!(b.basket, vec![Output(1)]);
        assert_eq!(b.running, vec![Brew { needs_min: 5, done_min: 5, what: Output(2) }]);
        b.credit(50); // still held, never lost or expired
        assert_eq!(b.running.len(), 1);
        assert_eq!(b.collect(), Some(Output(1)));
        assert_eq!((b.basket.clone(), b.running.len()), (vec![Output(2)], 0));
        assert_eq!(b.collect(), Some(Output(2)));
        assert_eq!(b.collect(), None);
    }

    #[test]
    fn old_saves_load_with_no_brews() {
        let b: Brews = serde_json::from_str("{}").unwrap();
        assert_eq!(b, Brews::default());
    }
}
