# Tests for offline schema parser boundaries

Source: [rust/xtask/tests/offline_schema.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/tests/offline_schema.rs). Pinned Git blob `10ff0d14fedd75d805d6921b22b2bdbdd65de515`.

**Observed source behavior:** Pinned tests assert the real helper is read and cover missing upgrade-only column, absent table, table constraints and write-value versus column distinctions.

**Continuation and compatibility contract:** Keep all existing named tests and ground expected results in exact fixture source. Add independent real-device migration/restore tests under their own candidate gate, not as a replacement.

**Acceptance and proof limit:** Empty scan must not pass; record whether this exact test suite actually ran. A green static test cannot certify the Flutter Hustle restart fixture.

Design-only; runtime evidence NotRun.
