# Bidirectional API contract tests

Pinned source: [rust/xtask/tests/contracts_cover_every_address.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/tests/contracts_cover_every_address.rs). Git blob `9525b9ba28534914db6d916e943c1f641d05e2e7`.

**Observed at the pin.** Tests require every published address covered exactly once, no orphan contracts, stable specs and retained handwritten detail/journal caveats.

**Implementation and preservation contract.** Keep both coverage directions and protect original detail; inferred schema from a generated path is not tested.

**Acceptance and floor.** Inject one missing, one orphan and one duplicate declaration; handcrafted warnings must survive regeneration.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).


---

## Candidate 99: source-anchored implementation readiness

# Ownership

This file owns verification fixture and assertions in [`rust/xtask/tests/contracts_cover_every_address.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/contracts_cover_every_address.rs). Start at the pinned review anchor **fn every_published_address_has_a_contract_and_every_contract_is_answered**, line 8; an anchor is not a verified runtime effect.

# Does not own

This file does not own production behavior, rollout authorization, or a guarantee beyond its exercised fixture. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/xtask/tests/contracts_cover_every_address.rs:51` (`fn a_path_is_documented_exactly_once() {`): The fixture asserts every path appears exactly once in its contract inventory.

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: Test path and method identities separately from textual count and preserve original route aliases until qualified.

# Integration

```text
qualified upstream component input
   ↓
rust/xtask/tests/contracts_cover_every_address.rs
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

File-specific proposed acceptance (NotRun): Provide a generated contract with duplicate entries for one GET path and a distinct POST method; report duplicate GET while retaining POST obligation.

A missing fixture is NotRun or Blocked, never a passing test. Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1746 · rust/xtask/tests/contracts_cover_every_address.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/contracts_cover_every_address.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/contracts_cover_every_address.rs.md)

Source Git blob: 9525b9ba28534914db6d916e943c1f641d05e2e7. Companion SHA-256: 60a72c9007906dcde9376d1801880cf2335827349b9c81abcce4b37c6e852a6a.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/Cargo.toml): xtask. Review type: test. Static source verified; runtime NotRun.

### Review anchors

- [fn every_published_address_has_a_contract_and_every_contract_is_answered, L8](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/contracts_cover_every_address.rs#L8)
- [fn the_inventory_is_large_enough_for_the_check_to_mean_something, L19](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/contracts_cover_every_address.rs#L19)
- [fn the_committed_specifications_are_what_the_generator_writes, L45](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/contracts_cover_every_address.rs#L45)

Local test declarations located: 6; not executed by this card.

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Freeze the observed or intended assertion, fixture seed, candidate and target profile. Compare both the baseline and changed results; an expected refusal requires a no-effect owner check when applicable.

[Shared Books contract](../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
