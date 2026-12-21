# Image inventory test fixtures

Pinned source: [rust/xtask/tests/image_claims.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/tests/image_claims.rs). Git blob `154979e7ebf1c6f7cf75d1d61656db33fee9c021`.

**Observed at the pin.** Tests match pulled and published owned images both directions and ignore an unrelated external image.

**Implementation and preservation contract.** Do not equate test with live registry availability, signature or deployment attestation.

**Acceptance and floor.** Test missing owned publication, unused published image and external unrelated image separately.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns verification fixture and assertions in [`rust/xtask/tests/image_claims.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/image_claims.rs). Start at the pinned review anchor **fn repository**, line 11; an anchor is not a verified runtime effect.

# Does not own

This file does not own production behavior, rollout authorization, or a guarantee beyond its exercised fixture. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/xtask/tests/image_claims.rs:70` (`fn an_image_nothing_publishes_is_reported() {`): The image-claim fixture checks references with no declared publication source.

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: Report unlinked image declaration separately from build readiness validation; a missing build log cannot be a published image result.

# Integration

```text
qualified upstream component input
   ↓
rust/xtask/tests/image_claims.rs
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

File-specific proposed acceptance (NotRun): A mock deployment manifest references image A and no workflow produces A; diagnostic identifies A as missing publication, with deployment status NotRun.

A missing fixture is NotRun or Blocked, never a passing test. Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1754 · rust/xtask/tests/image_claims.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/image_claims.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/image_claims.rs.md)

Source Git blob: 154979e7ebf1c6f7cf75d1d61656db33fee9c021. Companion SHA-256: cb07058918e9a21ce03838288198b350ce8f73cbc02a7b642aa5a9f3e21bdf2d.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/Cargo.toml): xtask. Review type: test. Static source verified; runtime NotRun.

### Review anchors

- [fn repository, L11](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/image_claims.rs#L11)
- [fn scratch, L19](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/image_claims.rs#L19)
- [fn write, L27](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/image_claims.rs#L27)

Local test declarations located: 4; not executed by this card.

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Freeze the observed or intended assertion, fixture seed, candidate and target profile. Compare both the baseline and changed results; an expected refusal requires a no-effect owner check when applicable.

[Shared Books contract](../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
