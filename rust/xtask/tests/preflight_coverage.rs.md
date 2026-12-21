# Preflight versus pipeline fixtures

Source: [rust/xtask/tests/preflight_coverage.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/tests/preflight_coverage.rs). Pinned Git blob `a6057be663321d255276637958c339d101a522e5`.

**Observed source behavior:** Tests a matching real repository read, detection of checks missing from preflight and rejection of empty preflight.

**Continuation and compatibility contract:** Preserve fixture expectations and static test independence. Test actual pipeline execution and required statuses separately for exact candidate.

**Acceptance and proof limit:** An empty preflight or CI-only analyzer must fail the corresponding contract. Matching command names does not mean either command actually ran.

Design-only; runtime evidence NotRun.


---

## Candidate 99: source-anchored implementation readiness

# Ownership

This file owns verification fixture and assertions in [`rust/xtask/tests/preflight_coverage.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/preflight_coverage.rs). Start at the pinned review anchor **fn repository**, line 11; an anchor is not a verified runtime effect.

# Does not own

This file does not own production behavior, rollout authorization, or a guarantee beyond its exercised fixture. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/xtask/tests/preflight_coverage.rs:90` (`fn a_preflight_that_checks_nothing_is_not_called_clean() {`): The preflight fixture treats a script performing no checks as not clean.

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: Coverage results require explicit expected check inventory and executed check evidence separately; absence cannot be passed.

# Integration

```text
qualified upstream component input
   ↓
rust/xtask/tests/preflight_coverage.rs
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

File-specific proposed acceptance (NotRun): Provide one synthetic script with no checks and one with a declaration but no real execution log; both retain incomplete runtime qualification.

A missing fixture is NotRun or Blocked, never a passing test. Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1757 · rust/xtask/tests/preflight_coverage.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/preflight_coverage.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/preflight_coverage.rs.md)

Source Git blob: a6057be663321d255276637958c339d101a522e5. Companion SHA-256: 0d409465e2108c41e13201dee7cd5586ad2090735476ada9b9653a1a84bb9925.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/Cargo.toml): xtask. Review type: test. Static source verified; runtime NotRun.

### Review anchors

- [fn repository, L11](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/preflight_coverage.rs#L11)
- [fn scratch, L19](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/preflight_coverage.rs#L19)
- [fn preflight_runs_every_check_the_pipelines_run, L29](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/preflight_coverage.rs#L29)

Local test declarations located: 3; not executed by this card.

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Freeze the observed or intended assertion, fixture seed, candidate and target profile. Compare both the baseline and changed results; an expected refusal requires a no-effect owner check when applicable.

[Shared Books contract](../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
