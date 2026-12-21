# Safe Rust and Book-policy suite

Pinned source: [rust/xtask/tests/standing_rules.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/tests/standing_rules.rs). Git blob `3e2e7da1c410c697fe4b6b43173b87018f765fbc`.

**Observed at the pin.** Covers crate-root attribute, actual unsafe versus discussion, tracked Python, Book-specific literals, defaults, invalid rules and compatibility fields.

**Implementation and preservation contract.** Keep parsed policy scope and explicit negative cases. Tests here do not certify every feature configuration or non-first-party dependency.

**Acceptance and floor.** Malformed rule data, empty scan and added progress field all fail; safe test/protocol exemptions are scoped.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).


## Reconciled owner-bound implementation handoff (NotRun)

Pinned source-backed: [standing_rules.rs](standing_rules.rs) line 68. The static source fixture expressly includes integration test roots in the scope of repository rule reporting rather than excluding them by role.

Required invariant: Document source-manifest coverage per declared root type; absence of a fixture or root scan is not a successful result.

Proposed acceptance (NotRun): Compare an inert manifest with a library root and a separate integration test root, one missing its rule marker; report the actual descriptor coverage independently of whether any test ran.

### Prior proposed design requirements (not runtime evidence)

#### Ownership

This file owns verification fixture and assertions in [`rust/xtask/tests/standing_rules.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/standing_rules.rs). Start at the pinned review anchor **fn repository**, line 13; an anchor is not a verified runtime effect.

#### Does not own

This file does not own production behavior, rollout authorization, or a guarantee beyond its exercised fixture. Use Safe Rust for implementation and native concurrency at the declared boundary.

#### Invariants

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

#### Integration

```text
qualified upstream component input
   ↓
rust/xtask/tests/standing_rules.rs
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

#### F1759 · rust/xtask/tests/standing_rules.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/standing_rules.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/standing_rules.rs.md)

Source Git blob: 3e2e7da1c410c697fe4b6b43173b87018f765fbc. Companion SHA-256: 1bbb17b899cee7fc82397c31e11eebebc8566f313f1c684c6a0d113590acae66.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/Cargo.toml): xtask. Review type: test. Static source verified; runtime NotRun.

### Review anchors

- [fn repository, L13](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/standing_rules.rs#L13)
- [fn scratch, L21](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/standing_rules.rs#L21)
- [fn write, L33](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/standing_rules.rs#L33)

Local test declarations located: 9; not executed by this card.

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Freeze the observed or intended assertion, fixture seed, candidate and target profile. Compare both the baseline and changed results; an expected refusal requires a no-effect owner check when applicable.

[Shared Books contract](../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
