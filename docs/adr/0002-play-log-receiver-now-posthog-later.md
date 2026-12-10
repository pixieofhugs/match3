# Play log goes to a tiny homeserver receiver now, PostHog in production

While Molly is the only player, the game uploads its play log (`events.log` lines) to a ~50-line Python receiver on the homeserver that writes SQLite, reachable only over Tailscale. Self-hosted PostHog wants 4 vCPU and 16 GB of RAM for a ClickHouse/Kafka stack built for many users. Its funnels, cohorts and A/B tests need many players to mean anything, so for one player raw rows plus a query are enough.

When the game goes to production (phase 3, store release), analytics move to **PostHog** (Molly, 2026-12-09), most likely PostHog Cloud rather than self-hosted. The upload loop stays the same: the on-device log is the outbox and a byte offset marks what was sent. Only the destination and the request body change (PostHog's `/batch/` JSON).

## Considered options
- **Self-hosted PostHog now:** fits on the homeserver only barely, beside the media server, and gives nothing a single player needs.
- **adb pull only:** works, but needs the phone plugged in.

## Consequences
- Plain HTTP is acceptable only because Tailscale encrypts the link. Production must use HTTPS.
- Before the store: an opt-in toggle, and a rule that journal answers, distraction app names and health data are never uploaded.
- A store or release build must not set `SIGILS_RECEIVER` (`build-android.sh` defaults it for Molly's sideloaded builds), and a store build path must fail if it is set.
- The Android manifest must keep the `INTERNET` permission.
