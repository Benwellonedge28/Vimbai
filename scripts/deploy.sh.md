# File companion: deploy.sh

**Exact source:** [scripts/deploy.sh](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/scripts/deploy.sh)

**Git blob:** `daa1783e072b4723ceb03d802366fb26ed70be1e` · 2227 bytes · mode `100755`

**Profile and scope:** Operator script. Scope applies to this pinned file only. [Implementation profiles](../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.


## Batch 108 readiness rider: Constrain rollout to approved overlay inventory

[Review scope](../review/BATCH-108-BUILD-DEPLOYMENT-PACKET.md). Existing design and scoped repository observations reconciled in this build and deployment packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `daa1783e072b4723ceb03d802366fb26ed70be1e`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Release Operations

**Typed input and preconditions:** Pinned script applies overlay then enumerates all Deployments in namespace, restarts and waits..

**Required result:** Qualified plan binds cluster/namespace, overlay and exact intended workload IDs/digests; reject unmatched items. Observe actual digest after rollout, not desired tags.

**Failure/no-effect boundary:** No production activation from plan, apply, restart or ready text alone; never alter unrelated deployment.

**Acceptance cases (NotRun):**

- B108-09-A: Extra preexisting unrelated deployment is untouched under qualified plan.
- B108-09-B: Rollout Ready at different actual image digest keeps release unqualified.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [scripts/deploy.sh:44](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/scripts/deploy.sh#L44).

Observed source: The pinned source comment states that partial deployment on previous images is explicitly not a successful release.

Required boundary: Release evidence identifies the entire declared deployment set, expected artifact edition and independently observed outcome for each component. A partial or unknown component is not a complete release; prior verified results remain historical, never silently upgrade the whole release.

**File-specific proposed acceptance (NotRun):** Synthetic inventory lists gateway, engine, sync and worker for release R2; first three observations match R2, worker still reports R1. Expected: release incomplete with component-specific discrepancy, no deployment or activation inferred. No cluster operation or actual rollout. NotRun.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`scripts/deploy.sh`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/scripts/deploy.sh). Start at the pinned review anchor **first non-blank line; semantic anchor review needed**, line 1; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority.

## Invariants

Revision 50 source observation at 2187ba166dcc (blob daa1783e072b4723ceb03d802366fb26ed70be1e): Script applies selected overlay and discovers deployments from cluster afterward.

Proposed readiness behavior: Validate intended namespace/target and immutable result digest per workload; successful rollout restart is not exact deployment proof.

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

## Integration

```text
qualified upstream component input
   ↓
scripts/deploy.sh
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

Proposed acceptance IDs DR02, DR03, DR06 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F1764 · scripts/deploy.sh

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/scripts/deploy.sh) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/scripts/deploy.sh.md)

Source Git blob: daa1783e072b4723ceb03d802366fb26ed70be1e. Companion SHA-256: 0fb1a5b0679687da980877fca66693743437eee45f2ba4dc02e223baf02b2a88.

Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [first non-blank line; semantic anchor review needed, L1](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/scripts/deploy.sh#L1)

#### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../rust/crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
