# Constellation runes, v1 (outline-only)

Molly liked these; kept for reference. Screenshot: `runes-v1.png`.
Stars and lines in unit coords (y down), drawn at 0.82 x piece radius.
Note: mint (hexagon + Y spoke) reads as a cube and gets confused with amber (square).

```rust
const RUNES: [Rune; 6] = [
    // rose: crescent moon
    Rune { stars: &[(0.58, -0.69), (-0.38, -0.82), (-0.9, 0.0), (-0.38, 0.82), (0.58, 0.69), (0.0, -0.6), (-0.35, 0.0), (0.0, 0.6)],
           lines: &[(0, 1), (1, 2), (2, 3), (3, 4), (0, 5), (5, 6), (6, 7), (7, 4)] },
    // amber: lantern square with a crossed heart
    Rune { stars: &[(-0.7, -0.7), (0.7, -0.7), (0.7, 0.7), (-0.7, 0.7), (0.0, 0.0)],
           lines: &[(0, 1), (1, 2), (2, 3), (3, 0), (0, 4), (4, 2), (1, 4), (4, 3)] },
    // sun: triangle with a heart star tied to each point
    Rune { stars: &[(0.0, -0.92), (0.82, 0.6), (-0.82, 0.6), (0.0, 0.12)],
           lines: &[(0, 1), (1, 2), (2, 0), (3, 0), (3, 1), (3, 2)] },
    // mint: hexagon bloom with a three-way spoke
    Rune { stars: &[(0.86, 0.0), (0.43, 0.75), (-0.43, 0.75), (-0.86, 0.0), (-0.43, -0.75), (0.43, -0.75), (0.0, 0.0)],
           lines: &[(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 0), (6, 0), (6, 2), (6, 4)] },
    // sky: diamond pierced by a comet line
    Rune { stars: &[(0.0, -0.95), (0.7, 0.0), (0.0, 0.95), (-0.7, 0.0), (0.0, -0.3), (0.0, 0.35)],
           lines: &[(0, 1), (1, 2), (2, 3), (3, 0), (0, 4), (4, 5), (5, 2)] },
    // violet: pentagram crown
    Rune { stars: &[(0.0, -0.92), (0.87, -0.28), (0.54, 0.74), (-0.54, 0.74), (-0.87, -0.28)],
           lines: &[(0, 2), (2, 4), (4, 1), (1, 3), (3, 0)] },
];
```
