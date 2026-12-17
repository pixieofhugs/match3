//! The built-Barn and built-Caves gates (#1545): an unbuilt one grows, pays and shelters nothing.
use coven_meta::barn::Animal;
use coven_meta::starlight::{Reward, MANA};
use coven_meta::{focus, garden, research::Study, xp, Save};

/// A save with the hen's level and a Caves nook planted; `barn` and `caves` say which places are built.
fn save(barn: bool, caves: bool) -> Save {
    let mut s = Save::new();
    s.progress.xp = xp::xp_for(Animal::Hen.arrives());
    s.caves.nooks[0].bud = Some(garden::Bud::Crystal(garden::Crystal::Ruby));
    for (built, study) in [(barn, Study::BarnPlans), (caves, Study::CavesMap)] {
        if built {
            s.research.grant(study);
        }
    }
    s
}

/// Settles a five-minute focus and returns the save.
fn settled(mut s: Save) -> Save {
    const T0: u64 = 1_000_000;
    s.focus = Some(focus::Session::start(T0, focus::DEFAULT_PRESET));
    let f = s.focus.as_mut().unwrap();
    f.recalc(T0 + 300, &mut s.bank, &[]);
    f.stop(T0 + 300);
    assert!(s.settle(T0 + 300, 0));
    s
}

#[test]
fn an_unbuilt_barn_idles_no_minutes_and_an_unbuilt_caves_grows_nothing() {
    let (open, shut) = (settled(save(true, true)), settled(save(false, false)));
    assert!(open.barn.idle_min > 0 && open.caves.nooks[0].grown > 0, "the built places do take the minutes");
    assert_eq!((shut.barn.idle_min, shut.caves.nooks[0].grown), (0, 0));
}

#[test]
fn an_unbuilt_barn_pays_mana_for_a_decor_star_and_offers_no_decor_home() {
    let (open, shut) = (save(true, false), save(false, false));
    assert!(matches!(open.star_reward(false, 2), Reward::Decor(_)), "silver star 3 is a lantern");
    assert_eq!(shut.star_reward(false, 2), Reward::Mana(MANA));
    assert!(open.built_barn().is_some() && shut.built_barn().is_none(), "the moth's decor homes come from built_barn");
}
