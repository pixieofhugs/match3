# Feed parcel sound hooks (#1057)

Times start when the player taps the waiting parcel. The animation emits these beats once as its clock crosses them. The sound agent can attach playback to the callback passed to `Preview::frame` in the Feed screen.

| Beat | Cue |
|---|---|
| `Arrive` | The parcel leaves Bumbleina’s hands. Allow 0.60 s for the flight and soft landing. |
| `Wobble` | A small rustle on the first waiting wobble and each 1.20 s after. Reduced motion skips this beat. |
| `Open` | Bow tug on tap, paper slipping away, then the lid lifting. Use the same cue for every gift. |
| `Burst(One)` | Pink light at 0.42 s. A single charm rises on its thread. |
| `Burst(Two)` | Pink light at 0.42 s. Place the second charm’s answer 0.34 s after the first. |
| `Burst(Rare)` | Gold spills at 0.42 s. The banner unfurls above the larger charm. |
| `Burst(Handmade)` | Pink light at 0.42 s as the stars appear. |
| `JackpotSting` | At 0.74 s, the handmade piece comes into view on its hanger. |
