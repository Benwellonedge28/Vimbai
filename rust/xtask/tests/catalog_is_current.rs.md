# Catalogue parity tests

Pinned source: [rust/xtask/tests/catalog_is_current.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/tests/catalog_is_current.rs). Git blob `9ffe1b58b8604cbe58fc7628ea578dfbd0b21e80`.

**Observed at the pin.** Tests assert exact gateway paths and ports, per-service ownership, committed generator output, readme accuracy and required checkout history.

**Implementation and preservation contract.** Retain history prerequisite and generator parity; do not normalize stale committed files as passing.

**Acceptance and floor.** Missing owner, duplicated route and stale generated domain file remain distinct failures.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).


---

## Candidate 99: source-anchored implementation readiness

# Ownership

This file owns verification fixture and assertions in [`rust/xtask/tests/catalog_is_current.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/catalog_is_current.rs). Start at the pinned review anchor **fn every_routed_service_appears_exactly_once**, line 12; an anchor is not a verified runtime effect.

# Does not own

This file does not own production behavior, rollout authorization, or a guarantee beyond its exercised fixture. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/xtask/tests/catalog_is_current.rs:12` (`fn every_routed_service_appears_exactly_once() {`): The existing catalogue regression checks each routed service has a single corresponding declaration.

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: Extend structural coverage to distinguish identical display labels with distinct service identities from duplicate declarations sharing one identity.

# Integration

```text
qualified upstream component input
   ↓
rust/xtask/tests/catalog_is_current.rs
   ↓
declared downstream component or operator
```

# Scalability

No semantic limit is imposed on the supported workload described by this file by this design. Existing limits remain visible compatibility behavior; meter work admitted by the interface explicitly and report a capacity or incomplete outcome.

# Determinism

Canonicalize fixture ordering and clock inputs; concurrent assertions must not depend on scheduling order.

# Resource safety

Bound fixture construction, isolation and expected owner readback; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Report unsupported, invalid or incomplete inputs distinctly; do not convert an unchecked outcome into success.

# Serialization

Use test-only data and deterministic fixture encoding; do not change production serialization.

# Testing

File-specific proposed acceptance (NotRun): Mock routed service IDs S1 and S2 sharing label and duplicate S2 declaration; preserve both IDs but report only duplicate S2.

A missing fixture is NotRun or Blocked, never a passing test. Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1745 · rust/xtask/tests/catalog_is_current.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/catalog_is_current.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/catalog_is_current.rs.md)

Source Git blob: 9ffe1b58b8604cbe58fc7628ea578dfbd0b21e80. Companion SHA-256: d1ecaef5b2d6cda961cf974fefabc19e0aad41f63c7c633274affa123c893284.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/Cargo.toml): xtask. Review type: test. Static source verified; runtime NotRun.

### Review anchors

- [fn every_routed_service_appears_exactly_once, L12](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/catalog_is_current.rs#L12)
- [fn every_service_has_an_owner_domain, L26](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/catalog_is_current.rs#L26)
- [fn ports_and_paths_are_the_gateways_own, L37](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/catalog_is_current.rs#L37)

Local test declarations located: 8; not executed by this card.

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Freeze the observed or intended assertion, fixture seed, candidate and target profile. Compare both the baseline and changed results; an expected refusal requires a no-effect owner check when applicable.

[Shared Books contract](../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
