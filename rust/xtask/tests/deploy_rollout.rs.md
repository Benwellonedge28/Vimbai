# Rollout coverage fixtures

Pinned source: [rust/xtask/tests/deploy_rollout.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/tests/deploy_rollout.rs). Git blob `4e065cbd0755de9f4746ae057ab8b022613cbe3f`.

**Observed at the pin.** Tests compare deployment declarations and rollout coverage, named single restart versus whole scope, and missing script.

**Implementation and preservation contract.** Keep checks static and tied to actual supported script invocation; not an instruction to deploy.

**Acceptance and floor.** One Deployment restarted for multi-Deployment overlay and missing script fail separately.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).


## Candidate 120: source-bound reconciliation (NotRun)

Pinned evidence: [rust/xtask/tests/deploy_rollout.rs](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/xtask/tests/deploy_rollout.rs#L85). The pinned test uses a scratch workflow definition and checks an omitted rollout-script reference.

Reconciliation rule: Retain an isolated omitted-reference fixture independent of the named-restart fixture; the expected observation is a static diagnostic, not a deployment result.

File-specific proposed acceptance (NotRun): Compare two inert fixture descriptions with equal overlay identity but one lacking the referenced rollout evidence; the omitted-reference case produces its own diagnostic, with no command invocation or workload change.

Archived requirements retained below as proposed design, not runtime or coverage evidence.

## Ownership

This file owns verification fixture and assertions in [`rust/xtask/tests/deploy_rollout.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/deploy_rollout.rs). Start at the pinned review anchor **fn repository**, line 11; an anchor is not a verified runtime effect.

## Does not own

This file does not own production behavior, rollout authorization, or a guarantee beyond its exercised fixture. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

## Integration

```text
qualified upstream component input
   ↓
rust/xtask/tests/deploy_rollout.rs
   ↓
declared downstream component or operator
```

## Scalability

No semantic limit is imposed on the supported workload described by this file by this design. Existing limits remain visible compatibility behavior; meter work admitted by the interface explicitly and report a capacity or incomplete outcome.

## Determinism

Canonicalize fixture ordering and clock inputs; concurrent assertions must not depend on scheduling order.

## Resource safety

Bound fixture construction, isolation and expected owner readback; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

## Errors

Report unsupported, invalid or incomplete inputs distinctly; do not convert an unchecked outcome into success.

## Serialization

Use test-only data and deterministic fixture encoding; do not change production serialization.

## Testing

A missing fixture is NotRun or Blocked, never a passing test. Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F1748 · rust/xtask/tests/deploy_rollout.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/deploy_rollout.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/deploy_rollout.rs.md)

Source Git blob: 4e065cbd0755de9f4746ae057ab8b022613cbe3f. Companion SHA-256: 71a563bf24a40ce8765dda1288c3b744efd800afa5abb9d67c83102b82b00e3d.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/Cargo.toml): xtask. Review type: test. Static source verified; runtime NotRun.

#### Review anchors

- [fn repository, L11](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/deploy_rollout.rs#L11)
- [fn scratch, L19](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/deploy_rollout.rs#L19)
- [fn write, L27](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/deploy_rollout.rs#L27)

Local test declarations located: 4; not executed by this card.

#### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Freeze the observed or intended assertion, fixture seed, candidate and target profile. Compare both the baseline and changed results; an expected refusal requires a no-effect owner check when applicable.

[Shared Books contract](../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
