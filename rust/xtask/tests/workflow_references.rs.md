# Workflow reference fixtures

Pinned source: [rust/xtask/tests/workflow_references.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/tests/workflow_references.rs). Git blob `8c8b3b54897ecf1c0d881bd0b1c0d1528bf4692c`.

**Observed at the pin.** Tests known job/action references, deleted dependency job and no-jobs workflow.

**Implementation and preservation contract.** Preserve negative fixtures; text checks are not valid YAML certification or execution evidence.

**Acceptance and floor.** Missing needs job and absent jobs block produce separate errors; compare with actual pipeline candidate later.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns verification fixture and assertions in [`rust/xtask/tests/workflow_references.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/workflow_references.rs). Start at the pinned review anchor **fn scratch**, line 9; an anchor is not a verified runtime effect.

# Does not own

This file does not own production behavior, rollout authorization, or a guarantee beyond its exercised fixture. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/xtask/tests/workflow_references.rs:43` (`fn a_workflow_that_needs_a_deleted_job_is_reported() {`): The workflow reference fixture checks dependency declarations that refer to absent jobs.

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: Retain missing job ID and declaring workflow path as distinct evidence, without assuming automatic substitution or changing workflow configuration.

# Integration

```text
qualified upstream component input
   ↓
rust/xtask/tests/workflow_references.rs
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

File-specific proposed acceptance (NotRun): Given mock jobs A and C where C lists absent B, report dangling edge C to B and preserve A's unrelated state; no CI edits or execution qualification.

A missing fixture is NotRun or Blocked, never a passing test. Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1761 · rust/xtask/tests/workflow_references.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/workflow_references.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/workflow_references.rs.md)

Source Git blob: 8c8b3b54897ecf1c0d881bd0b1c0d1528bf4692c. Companion SHA-256: 4399bde8a69fe2f7c340f8c62de5f62821fed4d9f9846145ee3fc9d9f9a33a1c.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/Cargo.toml): xtask. Review type: test. Static source verified; runtime NotRun.

### Review anchors

- [fn scratch, L9](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/workflow_references.rs#L9)
- [fn write, L20](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/workflow_references.rs#L20)
- [fn no_workflow_names_a_job_or_action_that_is_not_there, L29](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/workflow_references.rs#L29)

Local test declarations located: 3; not executed by this card.

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Freeze the observed or intended assertion, fixture seed, candidate and target profile. Compare both the baseline and changed results; an expected refusal requires a no-effect owner check when applicable.

[Shared Books contract](../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
