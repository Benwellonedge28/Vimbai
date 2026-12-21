# Rollout coverage check

Pinned source: [rust/xtask/src/deploy.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/deploy.rs). Git blob `a4f96110bc13829c6e2fb1be56e9ce6017a606df`.

**Observed at the pin.** rollout_problems reads deployment script and workflow-text rollout patterns to detect applies without complete rollout coverage.

**Implementation and preservation contract.** Preserve whole-estate versus named subset comparison. Do not use this read-only scan as a deployment, artifact identity or schema compatibility signal.

**Acceptance and floor.** Overlay apply followed by gateway-only restart reports incomplete; whole-namespace evidence requires separate actual executed witness.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).


## Candidate 120: source-bound reconciliation (NotRun)

Pinned evidence: [rust/xtask/src/deploy.rs](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/xtask/src/deploy.rs#L55). The pinned static checker reports when no matching deploy workflow was detected.

Reconciliation rule: Distinguish no input coverage from a scan with inspected deployment declarations and zero findings; static conformance is not successful release execution.

File-specific proposed acceptance (NotRun): Provide a synthetic workflow inventory containing only a build job; the local checker must retain the no-deploy-input finding rather than report verified rollout coverage; no cluster operation occurs.

Archived requirements retained below as proposed design, not runtime or coverage evidence.

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/xtask/src/deploy.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/deploy.rs). Start at the pinned review anchor **const DEPLOY_SCRIPT**, line 17; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Revision 50 source observation at 2187ba166dcc (blob a4f96110bc13829c6e2fb1be56e9ce6017a606df): Checker addresses rollout coverage across applied deployments.

Proposed readiness behavior: Static script conformance cannot prove deployed image, generation or all pods actually serving.

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

## Integration

```text
qualified upstream component input
   ↓
rust/xtask/src/deploy.rs
   ↓
declared downstream component or operator
```

## Scalability

No semantic limit is imposed on the supported workload described by this file by this design. Existing limits remain visible compatibility behavior; meter work admitted by the interface explicitly and report a capacity or incomplete outcome.

## Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

## Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

## Errors

Report unsupported, invalid or incomplete inputs distinctly; do not convert an unchecked outcome into success.

## Serialization

Record deployment role, actual artifact/config generations, target profile, cutoff and typed evidence independently. Redact secrets and protected identifiers.

Use the published format if the file defines one; otherwise introduce no new persisted/wire format.

## Testing

Proposed acceptance IDs DR02, DR03 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F1717 · rust/xtask/src/deploy.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/deploy.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/deploy.rs.md)

Source Git blob: a4f96110bc13829c6e2fb1be56e9ce6017a606df. Companion SHA-256: 7556b703964c78ab0f32b3eaf5a0549821916a70f16b2bceb5b31127748a10fe.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/Cargo.toml): xtask. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [const DEPLOY_SCRIPT, L17](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/deploy.rs#L17)
- [fn rollout_problems, L20](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/deploy.rs#L20)
- [fn named_deployment, L63](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/deploy.rs#L63)

#### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
