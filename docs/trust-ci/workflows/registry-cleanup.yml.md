# File companion: registry-cleanup.yml

**Exact source:** [.github/workflows/registry-cleanup.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/registry-cleanup.yml)

**Git blob:** `abcee637dc776409d2a44bb6023d9f0d0db92cfa` · 4027 bytes · mode `100644`

**Profile and scope:** CI/workflow. Scope applies to this pinned file only. [Implementation profiles](../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](WORKFLOWS-DESIGN.md).


## Batch 108 readiness rider: Preserve active and recovery artifacts

[Review scope](../../../review/BATCH-108-BUILD-DEPLOYMENT-PACKET.md). Existing design and scoped repository observations reconciled in this build and deployment packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `abcee637dc776409d2a44bb6023d9f0d0db92cfa`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Registry Operations

**Typed input and preconditions:** Pinned scheduled/manual retention enumerates bounded versions; warnings on delete failure..

**Required result:** Require full authenticated inventory and approved protection map, no deletion of active or pinned fallback digests; treat planning as no-op.

**Failure/no-effect boundary:** Partial inventory or unproved artifact usage blocks protected cleanup.

**Acceptance cases (NotRun):**

- B108-19-A: Incomplete result list prevents proposed eligibility.
- B108-19-B: Older digest used for tested rollback stays retained.


---

## Candidate 105: canonical companion reconciliation

# Ownership

This file owns the named automation workflow’s triggers, inputs, outputs and evidence gates in [`.github/workflows/registry-cleanup.yml`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/.github/workflows/registry-cleanup.yml). Start at the pinned review anchor **name**, line 1; an anchor is not a verified runtime effect.

# Does not own

This file does not own product semantics or approve releases merely because a job succeeds.

# Invariants

Exact source observation at [pinned file](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/.github/workflows/registry-cleanup.yml#L19): A cleanup plan or job declaration does not prove any artifact removal; retain separate reviewed candidate and observed effect records.

Revision 50 source observation at 2187ba166dcc (blob abcee637dc776409d2a44bb6023d9f0d0db92cfa): Dedicated registry cleanup workflow exists separately from delivery.

Proposed readiness behavior: Preserve digests referenced by active, rollback and recovery plans until owner releases holds.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Bind build digest, job and exact deployment profile. Do not infer release from a passed job on different inputs.

# Integration

```text
provider input or owner evidence
   ↓
.github/workflows/registry-cleanup.yml
   ↓
qualified view or downstream adapter
```

# Scalability

No semantic limit is imposed on provider result size or supported workload cardinality by this design. Existing limits remain visible compatibility behavior; meter window, output, and retry work explicitly and report a capacity or incomplete outcome.

# Determinism

Pin action revisions, matrix, artifact and environment. Separate skipped, failed and passed checks.

# Resource safety

Bound job concurrency, artifact retention and credentials; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Distinguish unavailable provider, unsupported shape, incomplete data and an explicit refusal.

# Serialization

Record deployment role, actual artifact/config generations, target profile, cutoff and typed evidence independently. Redact secrets and protected identifiers.

Preserve versioned workflow input/output names and artifact digests; never export credentials or secret logs.

# Testing

File-specific proposed acceptance (NotRun): Given inert image inventory and proposed cleanup count two but no outcome receipt, report two candidates and zero confirmed removals.

Proposed acceptance IDs DR02, DR06 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Validate job dependencies and required-check coverage; verify conditional or skipped jobs do not qualify deployment. Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned canonical companion retained verbatim above.]


---

# F0011 · .github/workflows/registry-cleanup.yml

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/.github/workflows/registry-cleanup.yml) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/docs/trust-ci/workflows/registry-cleanup.yml.md)

Source Git blob: abcee637dc776409d2a44bb6023d9f0d0db92cfa. Companion SHA-256: 158e8f5273ad04f8e7a65015d9c5a78bde132d9e29078eef989e1d99a1e123a8.

Review type: workflow. Static source verified; runtime NotRun.

### Review anchors

- [name, L1](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/.github/workflows/registry-cleanup.yml#L1)
- [on, L3](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/.github/workflows/registry-cleanup.yml#L3)
- [jobs, L18](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/.github/workflows/registry-cleanup.yml#L18)

### Implementation boundary

**Preserve:** Bind build digest, job and exact deployment profile. Do not infer release from a passed job on different inputs.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Compare triggers, permission scope and required check identity in the evaluated base/candidate configuration. Record executed job and exact event and artifact. A YAML declaration and a skipped step are not coverage.

[Shared Books contract](../../../rust/crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
