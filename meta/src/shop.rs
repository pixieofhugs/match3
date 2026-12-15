//! The moth tailor (#913, part of #445): a traveling cart on the Map that sells the outfits and records that already
//! exist, for starshine (#444). He is here 3 nights and away 2, his lanterns rotate each visit, and every item comes back.
//! What she buys is kept in `Shop`; a save from before the shop owns everything it already had.
use crate::{copy::Pronouns, records, Save};
use serde::{Deserialize, Serialize};

/// Nights he stays, nights he is away, and the cycle they make.
pub const HERE: u64 = 3;
pub const AWAY: u64 = 2;
const CYCLE: u64 = HERE + AWAY;
/// The outfits (the wardrobe's: star dress, overalls, prince coat) and the records he sells, in starshine.
pub const OUTFITS: usize = 3;
pub const OUTFIT_PRICE: u32 = 120;
pub const RECORD_PRICE: u32 = 60;
/// The records only he sells: two per place. A new save starts without them; an old save already holds them in its stacks.
pub const RECORDS: [usize; 6] = [12, 13, 19, 20, 8, 9];
/// Lanterns on his cart at once.
pub const LANTERNS: usize = 3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Visit {
    /// Here tonight, with this many nights still to come after it.
    Here { nights_left: u64 },
    /// Away, back in this many nights.
    Away { back_in: u64 },
}

/// Where he is on `day`.
pub fn visit(day: u64) -> Visit {
    let d = day % CYCLE;
    if d < HERE { Visit::Here { nights_left: HERE - 1 - d } } else { Visit::Away { back_in: CYCLE - d } }
}

/// Which visit `day` is in, for rotating the lanterns.
pub fn visit_no(day: u64) -> u64 {
    day / CYCLE
}

/// The outfits on his lanterns this visit: all three he has, each visit starting one along.
pub fn outfit_stock(visit_no: u64) -> [usize; OUTFITS] {
    std::array::from_fn(|i| (i + visit_no as usize) % OUTFITS)
}

/// The records on his lanterns this visit: three of his six, the other three next visit.
pub fn record_stock(visit_no: u64) -> [usize; LANTERNS] {
    std::array::from_fn(|i| RECORDS[(i + LANTERNS * visit_no as usize) % RECORDS.len()])
}

/// The outfit her title wears until the wardrobe changes it (she/her star dress, he/him prince coat, else overalls).
pub fn title_outfit(p: &Pronouns) -> u8 {
    if *p == Pronouns::she_her() { 0 } else if *p == Pronouns::he_him() { 2 } else { 1 }
}

/// Which place's stack a record plays in (`records::PLACES` order).
pub fn place_of(track: usize) -> usize {
    [&records::HOME_SLOTS[..], &records::BOARD_SLOTS, &records::FOCUS_SLOTS].iter().position(|s| s.contains(&track)).unwrap_or(0)
}

/// What she has bought from him.
#[derive(Clone, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Shop {
    /// True only for a save made after the shop: it starts with its title's outfit and without his records. A save from
    /// before (the flag absent) owns every outfit and record it could use, so it never loses one.
    pub fresh: bool,
    pub outfits: Vec<u8>,
    pub records: Vec<usize>,
}

impl Shop {
    /// Nothing bought: left out of the file, so a save that never shopped keeps its old layout.
    pub fn is_empty(&self) -> bool {
        !self.fresh && !self.bought()
    }

    /// Has bought anything.
    pub fn bought(&self) -> bool {
        !self.outfits.is_empty() || !self.records.is_empty()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lack {
    /// Not enough starshine; the gap.
    Short(u32),
    Owned,
    /// Not on his cart at all.
    NotSold,
}

impl Save {
    /// Hers to wear: her starter (kept at first meet) or bought; an old save owns all three.
    pub fn owns_outfit(&self, i: u8) -> bool {
        !self.shop.fresh || self.shop.outfits.contains(&i)
    }

    /// Hers to play: not one of his, or bought; an old save owns them all.
    pub fn owns_record(&self, track: usize) -> bool {
        !self.shop.fresh || !RECORDS.contains(&track) || self.shop.records.contains(&track)
    }

    /// Buys outfit `i` with starshine; the wardrobe has it from now on.
    pub fn buy_outfit(&mut self, i: u8) -> Result<(), Lack> {
        if i as usize >= OUTFITS {
            return Err(Lack::NotSold);
        }
        if self.owns_outfit(i) {
            return Err(Lack::Owned);
        }
        self.pay(OUTFIT_PRICE)?;
        self.shop.outfits.push(i);
        Ok(())
    }

    /// Buys record `track` with starshine; it joins the end of its place's stack and replaces nothing.
    pub fn buy_record(&mut self, track: usize) -> Result<(), Lack> {
        if !RECORDS.contains(&track) {
            return Err(Lack::NotSold);
        }
        if self.owns_record(track) {
            return Err(Lack::Owned);
        }
        self.pay(RECORD_PRICE)?;
        self.shop.records.push(track);
        self.records.add(place_of(track), track);
        Ok(())
    }

    fn pay(&mut self, price: u32) -> Result<(), Lack> {
        let short = price.saturating_sub(self.starshine);
        if self.spend_starshine(price) { Ok(()) } else { Err(Lack::Short(short)) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn he_is_here_three_nights_and_away_two_and_the_lanterns_rotate_each_visit() {
        let nights: Vec<Visit> = (0..5).map(visit).collect();
        assert_eq!(nights, [Visit::Here { nights_left: 2 }, Visit::Here { nights_left: 1 }, Visit::Here { nights_left: 0 }, Visit::Away { back_in: 2 }, Visit::Away { back_in: 1 }]);
        assert_eq!(visit(5), visit(0), "he comes back");
        assert_eq!((visit_no(4), visit_no(5)), (0, 1));
        assert_ne!(record_stock(0), record_stock(1), "the records change each visit");
        assert_ne!(outfit_stock(0), outfit_stock(1));
        let mut seen: Vec<usize> = (0..2).flat_map(record_stock).collect();
        seen.sort_unstable();
        let mut all = RECORDS.to_vec();
        all.sort_unstable();
        assert_eq!(seen, all, "every record comes back");
        assert_eq!(record_stock(0), record_stock(2));
    }

    #[test]
    fn buying_an_outfit_spends_starshine_and_hers_it_stays() {
        let mut s = Save::new();
        s.meet(Default::default()); // she/her: the star dress is hers; overalls are for sale
        assert!(s.owns_outfit(0) && !s.owns_outfit(1));
        assert_eq!(s.buy_outfit(1), Err(Lack::Short(OUTFIT_PRICE)), "no starshine");
        s.credit_starshine(OUTFIT_PRICE + 5);
        assert_eq!(s.buy_outfit(0), Err(Lack::Owned));
        assert_eq!(s.buy_outfit(1), Ok(()));
        assert_eq!((s.starshine, s.owns_outfit(1)), (5, true));
        assert_eq!(s.buy_outfit(1), Err(Lack::Owned), "never twice");
        assert_eq!(s.buy_outfit(2), Err(Lack::Short(OUTFIT_PRICE - 5)));
        assert_eq!(s.starshine, 5, "a short buy spends nothing");
        assert_eq!(s.buy_outfit(9), Err(Lack::NotSold));
    }

    #[test]
    fn an_old_save_owns_all_three_outfits_after_load_even_wearing_one() {
        let mut s = Save::new();
        s.bumbleina = Some(crate::copy::Bumbleina { worn: Some(0), ..Default::default() });
        let mut json: serde_json::Value = serde_json::from_str(&s.to_json()).unwrap();
        json.as_object_mut().unwrap().remove("shop"); // a file from before the shop
        let old: Save = serde_json::from_value(json).unwrap();
        assert!((0..3).all(|i| old.owns_outfit(i)), "nothing it could wear is lost");
        assert!(RECORDS.iter().all(|&t| old.owns_record(t)));
        assert!(!Save::new().owns_outfit(1), "only a new save starts with its title's outfit");
    }

    #[test]
    fn a_new_save_owns_only_its_first_pick_whatever_her_title_becomes() {
        let mut s = Save::new();
        assert!((0..3).all(|i| !s.owns_outfit(i)), "nothing before she is met");
        s.meet(crate::copy::Bumbleina { worn: Some(1), ..Default::default() });
        assert_eq!((s.owns_outfit(0), s.owns_outfit(1), s.owns_outfit(2)), (false, true, false));
        s.meet(crate::copy::Bumbleina { worn: Some(2), pronouns: Pronouns::he_him(), ..Default::default() });
        assert_eq!((s.owns_outfit(1), s.owns_outfit(2)), (true, false), "a later meet grants nothing and keeps the first");
        let mut t = Save::new();
        t.meet(Default::default()); // she/her, nothing worn: the star dress
        assert_eq!(t.bumbleina.as_ref().and_then(|b| b.worn), Some(0), "the first meet puts the starter on her");
        t.meet(crate::copy::Bumbleina { pronouns: Pronouns::he_him(), ..Default::default() });
        assert_eq!((t.owns_outfit(0), t.owns_outfit(2)), (true, false), "a new title keeps the starter, adds no coat");
        assert_eq!(t.bumbleina.as_ref().and_then(|b| b.worn), Some(0), "and she still wears it, not the coat");
    }

    #[test]
    fn a_bought_record_joins_its_stack_and_replaces_nothing() {
        let mut s = Save::new();
        let (track, place) = (RECORDS[0], place_of(RECORDS[0]));
        assert!(!s.owns_record(track), "a new save starts without his records");
        let before = s.records.stack(place).to_vec();
        assert_eq!(s.buy_record(track), Err(Lack::Short(RECORD_PRICE)));
        s.credit_starshine(RECORD_PRICE);
        assert_eq!(s.buy_record(track), Ok(()));
        assert_eq!(s.starshine, 0);
        assert!(s.owns_record(track));
        assert_eq!(s.records.stack(place).to_vec(), [before, vec![track]].concat(), "at the end of the stack, the others kept");
        assert_eq!(s.buy_record(track), Err(Lack::Owned));
        assert_eq!(s.buy_record(0), Err(Lack::NotSold), "only his records are sold");
        let old = Save { shop: Shop::default(), ..Save::new() };
        assert!(RECORDS.iter().all(|&t| old.owns_record(t)), "an old save already has them all");
    }
}
