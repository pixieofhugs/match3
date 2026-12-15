//! Par (#1007): the Fair bot's mean moves left on a win. Mana above it in the moves orb is gold; a win with at
//! least that many left pays a seed one rarity tier higher.
use crate::level_pay::LEVEL_PAY;

/// Level `level`'s (1-based) par, or 0 when it has none: no `LEVEL_PAY` row, or par is the whole move limit.
pub fn par(level: usize) -> u32 {
    LEVEL_PAY.get(level.wrapping_sub(1)).map_or(0, |p| if p.left < p.moves { p.left } else { 0 })
}

/// Whether a win with `moves_left` moves beat (met) level `level`'s par.
pub fn beaten(level: usize, moves_left: u32) -> bool {
    let p = par(level);
    p > 0 && moves_left >= p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn par_is_the_level_pay_mean_left() {
        assert_eq!(par(13), 11);
        assert_eq!((par(0), par(LEVEL_PAY.len() + 1)), (0, 0));
        assert!(!beaten(13, 10) && beaten(13, 11) && beaten(13, 22) && !beaten(0, 99));
    }
}
