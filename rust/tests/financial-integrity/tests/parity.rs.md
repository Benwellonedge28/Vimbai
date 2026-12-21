# Historical calculation fixture parity

Pinned source: [rust/tests/financial-integrity/tests/parity.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/tests/financial-integrity/tests/parity.rs). Git blob `b3d068d11f37316cb39be37cfa91bdc9097b7db3`.

**Observed at the pin.** Reads archived parity fixtures and runs Treasury analytics and absorption costing mappings with explicit fixture/service coverage checks.

**Implementation and preservation contract.** Keep fixture bytes read-only. Historical numeric parity is not proof of current policy correctness or mounted route behavior.

**Acceptance and floor.** A changed output or fixture for an unhandled service fails; no auto-updating expected figures.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


---

## Candidate 108: source-anchored implementation readiness

# Ownership

This file owns verification fixture and assertions in [`rust/tests/financial-integrity/tests/parity.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/tests/financial-integrity/tests/parity.rs). Start at the pinned review anchor **fn parity_dir**, line 17; an anchor is not a verified runtime effect.

# Does not own

This file does not own production behavior, rollout authorization, or a guarantee beyond its exercised fixture. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/tests/financial-integrity/tests/parity.rs:110` (`fn every_fixture_names_a_service_this_file_checks() {`): The parity suite includes an explicit fixture-to-service coverage check independent of numeric comparison.

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: Retain fixture filename, expected calculation service reference and observed result status as distinct evidence; identical figure cannot substitute for absent service mapping.

# Integration

```text
qualified upstream component input
   ↓
rust/tests/financial-integrity/tests/parity.rs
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

File-specific proposed acceptance (NotRun): Mock fixture A names existing comparison service and B names unknown one; report A mapping known and B unmapped, with actual calculations NotRun.

A missing fixture is NotRun or Blocked, never a passing test. Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1700 · rust/tests/financial-integrity/tests/parity.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/tests/financial-integrity/tests/parity.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/tests/financial-integrity/tests/parity.rs.md)

Source Git blob: b3d068d11f37316cb39be37cfa91bdc9097b7db3. Companion SHA-256: 9e66e6d7b5d71d592daaabe5865886e55a83e097de5b7cab016da1fb6e104430.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/tests/financial-integrity/Cargo.toml): vimbai_financial_integrity. Review type: test. Static source verified; runtime NotRun.

### Review anchors

- [fn parity_dir, L17](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/tests/financial-integrity/tests/parity.rs#L17)
- [fn fixtures, L22](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/tests/financial-integrity/tests/parity.rs#L22)
- [fn cases, L47](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/tests/financial-integrity/tests/parity.rs#L47)

Local test declarations located: 3; not executed by this card.

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Freeze the observed or intended assertion, fixture seed, candidate and target profile. Compare both the baseline and changed results; an expected refusal requires a no-effect owner check when applicable.

[Shared Books contract](../../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
