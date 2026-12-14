# Starshine Sigils animation audit

**First pick: the board swipe.** Every ordinary move asks the player to follow two small, glowing runes. They used to occupy the same point on a successful exchange and on a refusal. For an instant the two outcomes looked alike, right where the player was looking. The match pop and falling jewels on either side of that moment already have distinct poses.

The new exchange takes 120 ms. The two runes travel on opposite arcs, stretch along the swipe and settle in their new cells. A refusal takes 240 ms. The rims meet, compress and recoil into their original cells. Calm pages gives the exchange a straight path and the refusal a small inward nudge. Both gestures use the original input and resolution clocks. The clips below are crops from real swipes on the same seeded level at desktop phone size.

![Match on the left, no match on the right. Two runes pass on separate arcs or bump back into place.](shots/board-swipe.gif)

[Compare the original and updated swipes at full and quarter speed.](shots/board-swipe-before-after.mp4)

## Where motion would help

I reviewed the player-facing board, focus, onboarding, care, collection and settings paths at `7c59002`. I ranked these by how often a player encounters them and what information the movement could convey. The two swipes were also captured in play. The remaining observations come from the screen renderers and their event handlers.

| Priority | Interaction | Original observation | Animation direction |
| --- | --- | --- | --- |
| 1 · [replay](shots/board-swipe-before-after.mp4) | Board swipe | Both jewels previously slid on one line, obscuring their identities at the crossing. A failed swipe took the same line halfway back. | Give success a passing gesture and failure a collision, as in the replay. |
| 2 · [replay](shots/garden-watering-before-after.mp4) | Plant & Pour — Water it | The cloud rains in the preview. A successful tap spends the mana, saves the bud, plays the pour sound and leaves the sheet. There is no particular drop that marks the actual planting. | The illustrated packet opens and releases one luminous seed into the soil. Rain follows the seed, and a sprout appears at the landing point. |
| 3 · [replay](shots/feed-bite-before-after.mp4) | Feed — the bite | The spoonful reaches Bumbleina, the glow and “mm!” land on cue, and her chibi keeps the same expression. | Close her eyes for the bite and lift one cheek on the existing savour beat. The food has already supplied all the travel this needs. |
| 4 · [replay](shots/board-boundary-before-after.mp4) | Board — swipe into a fixed blocker or the board edge | The held jewel loses its pickup pose. The two-jewel rejection only plays when both cells hold movable pieces. | Tip the held rune toward the boundary and let it settle against that edge. Leave the blocker planted. |
| 5 · [replay](shots/goal-completion-before-after.mp4) | Board — last piece required for a goal | Motes fly to the socket and the arc fills. The remaining number then becomes a tick in the same little tag. | Draw the tick on the last arrival and let the socket close around it once. This identifies which goal just finished during a cascade. |
| 6 · [replay](shots/bumbleina-reactions-before-after.mp4) | Home, Reunion and end cards — Bumbleina reacting | The thought clouds, gifts and card entrances move around a single chibi drawing for each occasion. A held greeting or consolation pose can last the whole visit. | On Home or Reunion, finish the greeting with a hand settling at the wrist. On Out of Moves, let her eyes turn toward the sleepy spell. Fit the hand and eye motion to each of the three character drawings. |
| 7 · [replay](shots/idle-hint-before-after.mp4) | Board — idle hint | Two identical rings pulse on the legal pair. They identify the cells, but give little sense of the gesture. | Let the two runes lean along their shared axis once, then pause long enough to try it. |
| 8 · [replay](shots/journal-write-back-before-after.mp4) | Journal — Write back | Saving the answer immediately requests Back. The seed in the paper corner and her written thanks are drawn from the answered state and can be missed on the way out. | Uncover the seed seal as the ink dries. Let the seal carry the acknowledgement into the existing exit. |
| 9 · [replay](shots/board-gravity-before-after.mp4) | Board — gravity across different drop heights | All moving jewels switch to the same stretched pose and land on the same frame, whether they fell one row or several. The landing already has a squash. | Build stretch with fall speed. Give a short drop a softer landing and a tall drop a deeper squash. |
| 10 · [replay](shots/tower-hit-before-after.mp4) | Board — surviving tower hits | The damage drawing advances after a hit. The tower has a bespoke effect when it finally breaks, but earlier hits have no local impact beat. | Amber light runs up the wall from the hit, the windows brighten, and the crooked hat tips and springs back. |
| 11 | Garden plots, Barn stalls, Cave nooks and Kitchen burners — changing selection | The locket marks the selection and the large arch immediately shows its contents. Repeated taps can make it hard to connect the chosen locket to the scene above. | Carry a short wash of the selected locket's light to the arch as the new contents appear. Keep repeated selections interruptible. |
| 12 | Level Start and board satchel — selecting or arming a charm | The selection ring switches on. The charm's later flight or activation is expressive, while the moment it becomes armed is easy to miss. | Tip the pendant out of its pocket toward the board and let it tuck back when deselected. |
| 13 | Herbarium — tabs and taped specimens | The selected bookmark changes length, the six specimens change together, and picking a specimen replaces the detail drawing. | Pull the bookmark down into place and turn the paper from that edge. Selecting a specimen only needs a small lift at its taped corner. |
| 14 | Board HUD — spending a move | The orb reads the new move count and fill immediately. Low moves already have a warning pulse. | Send one ripple down the surface on spend, with its crest timed to the jewels landing. Keep the new number readable throughout. |
| 15 | Create — changing title and character art | The selected title can replace the portrait with a different drawing in the same arch in one frame. | Make the mirror catch the light for a brief dissolve between the two portraits. |
| 16 | Settings and Distraction Apps — toggles and editing the list | A lit socket breathes once on, but the light switches state at once. Adding or removing an app makes the following rows jump. | Fade the socket filament up or down. Slide the remaining rows by one row height so the eye can follow the app it was reading. |

The focus dial's sockets already pop as you wind it. Harvests already travel into the pantry, cooking carries a newly discovered recipe to the book, and the last cast carries its payout into the total. Those moments give the player a source, a destination and a visible arrival.

## Animation reading

Christopher Totten describes applying squash during the start of a player action and keeping follow-through short enough to preserve control. That informed the decision to spend the swipe's existing frames on shape and spacing. [12 principles for game animation](https://www.gamedeveloper.com/game-platforms/12-principles-for-game-animation)

Steve Swink connects immediate feedback with learning a game's controls. I used that to prioritize two clearly different answers to the same gesture. [Principles of Virtual Sensation](https://www.gamedeveloper.com/design/principles-of-virtual-sensation)
