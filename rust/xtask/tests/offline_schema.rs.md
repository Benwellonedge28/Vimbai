# Tests for offline schema parser boundaries

Source: [rust/xtask/tests/offline_schema.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/tests/offline_schema.rs). Pinned Git blob `10ff0d14fedd75d805d6921b22b2bdbdd65de515`.

**Observed source behavior:** Pinned tests assert the real helper is read and cover missing upgrade-only column, absent table, table constraints and write-value versus column distinctions.

**Continuation and compatibility contract:** Keep all existing named tests and ground expected results in exact fixture source. Add independent real-device migration/restore tests under their own candidate gate, not as a replacement.

**Acceptance and proof limit:** Empty scan must not pass; record whether this exact test suite actually ran. A green static test cannot certify the Flutter Hustle restart fixture.

Design-only; runtime evidence NotRun.


## Reconciled owner-bound implementation handoff (NotRun)

Pinned source-backed: [offline_schema.rs](offline_schema.rs) line 51. The pinned fixture declaration distinguishes a column present only in an upgraded schema from a column a fresh installation actually creates.

Required invariant: Keep fresh and upgrade schema-description identities distinct; a reported missing fresh column cannot be suppressed solely because an upgrade descriptor lists it.

Proposed acceptance (NotRun): Compare two synthetic schema records, one with a column present only in its upgrade description and one present in both; require distinct coverage descriptions without deploying or writing a database.

### Prior proposed design requirements (not runtime evidence)

#### Ownership

This file owns verification fixture and assertions in [`rust/xtask/tests/offline_schema.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/offline_schema.rs). Start at the pinned review anchor **fn repo**, line 13; an anchor is not a verified runtime effect.

#### Does not own

This file does not own production behavior, rollout authorization, or a guarantee beyond its exercised fixture. Use Safe Rust for implementation and native concurrency at the declared boundary.

#### Invariants

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

#### Integration

```text
qualified upstream component input
   ↓
rust/xtask/tests/offline_schema.rs
   ↓
declared downstream component or operator
```

#### Scalability

No semantic limit is imposed on the supported workload described by this file by this design. Existing limits remain visible compatibility behavior; meter work admitted by the interface explicitly and report a capacity or incomplete outcome.

#### Determinism

Canonicalize fixture ordering and clock inputs; concurrent assertions must not depend on scheduling order.

#### Resource safety

Bound fixture construction, isolation and expected owner readback; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

#### Errors

Report unsupported, invalid or incomplete inputs distinctly; do not convert an unchecked outcome into success.

#### Serialization

Use test-only data and deterministic fixture encoding; do not change production serialization.

#### Testing

A missing fixture is NotRun or Blocked, never a passing test. Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---



---

#### F1755 · rust/xtask/tests/offline_schema.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/offline_schema.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/offline_schema.rs.md)

Source Git blob: 10ff0d14fedd75d805d6921b22b2bdbdd65de515. Companion SHA-256: 34ea9a830f11e0622e24cc46b060e12e3e0032bbfd3531902417b649ff69f976.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/Cargo.toml): xtask. Review type: test. Static source verified; runtime NotRun.

### Review anchors

- [fn repo, L13](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/offline_schema.rs#L13)
- [fn everything_the_app_writes_is_a_column_a_fresh_install_has, L21](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/offline_schema.rs#L21)
- [fn the_scan_actually_reads_something, L31](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/offline_schema.rs#L31)

Local test declarations located: 6; not executed by this card.

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Freeze the observed or intended assertion, fixture seed, candidate and target profile. Compare both the baseline and changed results; an expected refusal requires a no-effect owner check when applicable.

[Shared Books contract](../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
