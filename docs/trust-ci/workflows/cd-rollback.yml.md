# File companion: cd-rollback.yml

**Exact source:** [.github/workflows/cd-rollback.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/cd-rollback.yml)

**Git blob:** `74a3edd261f762ca6cef1e497818355f885df08f` · 2440 bytes · mode `100644`

**Profile and scope:** CI/workflow. Scope applies to this pinned file only. [Implementation profiles](../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](WORKFLOWS-DESIGN.md).


## Batch 108 readiness rider: Preserve explicit rollback scope

[Review scope](../../../review/BATCH-108-BUILD-DEPLOYMENT-PACKET.md). Existing design and scoped repository observations reconciled in this build and deployment packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `74a3edd261f762ca6cef1e497818355f885df08f`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Release Operations

**Typed input and preconditions:** Pinned manual version/service; blank selects gateway rather than all; rollout status checked..

**Required result:** Show exact selected scope and independently verified previous compatible image/backends; record data history separately.

**Failure/no-effect boundary:** No rewind, implicit all-services, or receipt from unchanged labels.

**Acceptance cases (NotRun):**

- B108-16-A: Blank compatibility request targets gateway only.
- B108-16-B: Healthy pod with wrong expected prior digest fails qualified rollback.


## Batch 117 implementation handoff

A prior image tag alone is not a safe rollback approval; verify one-writer state and post-activation effect history before a version change. [Cutover implementation handoff](../../../review/BATCH-117-IMPLEMENTATION-HANDOFF.md).


---

## Candidate 105: canonical companion reconciliation

# Ownership

This file owns the named automation workflow’s triggers, inputs, outputs and evidence gates in [`.github/workflows/cd-rollback.yml`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/.github/workflows/cd-rollback.yml). Start at the pinned review anchor **name**, line 1; an anchor is not a verified runtime effect.

# Does not own

This file does not own product semantics or approve releases merely because a job succeeds.

# Invariants

Exact source observation at [pinned file](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/.github/workflows/cd-rollback.yml#L18): The rollback workflow declares a rollback job; requested rollback target and observed restored deployment must remain separate evidence.

Revision 50 source observation at 2187ba166dcc (blob 74a3edd261f762ca6cef1e497818355f885df08f): Production rollback is separately operated.

Proposed readiness behavior: Disallow old writer if expanded schema/history unsupported; preserve protection while repairing forward.

Revision 44 source observation at 2187ba166dcc (blob 74a3edd261f762ca6cef1e497818355f885df08f): Rollback has explicit environment and can skip without kubeconfig.

Proposed protected behavior: Allow reversal only if old writer preserves expanded schema and durable receipts; otherwise retain protected reads and repair forward.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Bind build digest, job and exact deployment profile. Do not infer release from a passed job on different inputs.

# Integration

```text
provider input or owner evidence
   ↓
.github/workflows/cd-rollback.yml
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

Encode scoped stable identity, stage and schema revision, source cut and receipt separately. Never substitute a default value for missing evidence.

Preserve versioned workflow input/output names and artifact digests; never export credentials or secret logs.

# Testing

File-specific proposed acceptance (NotRun): In inert run metadata, target R1 and observed deployment R2 differ; report requested R1 and observed R2, not rollback complete.

Proposed acceptance IDs DR05, DR06 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs SR05, SR12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Validate job dependencies and required-check coverage; verify conditional or skipped jobs do not qualify deployment. Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned canonical companion retained verbatim above.]


---

# F0003 · .github/workflows/cd-rollback.yml

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/.github/workflows/cd-rollback.yml) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/docs/trust-ci/workflows/cd-rollback.yml.md)

Source Git blob: 74a3edd261f762ca6cef1e497818355f885df08f. Companion SHA-256: e47ea79c44d874f25576bd44d9ea595be9408150d29b31140e2a0ee17868b37a.

Review type: workflow. Static source verified; runtime NotRun.

### Review anchors

- [name, L1](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/.github/workflows/cd-rollback.yml#L1)
- [on, L3](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/.github/workflows/cd-rollback.yml#L3)
- [jobs, L17](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/.github/workflows/cd-rollback.yml#L17)

### Implementation boundary

**Preserve:** Bind build digest, job and exact deployment profile. Do not infer release from a passed job on different inputs.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Compare triggers, permission scope and required check identity in the evaluated base/candidate configuration. Record executed job and exact event and artifact. A YAML declaration and a skipped step are not coverage.

[Shared Books contract](../../../rust/crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
