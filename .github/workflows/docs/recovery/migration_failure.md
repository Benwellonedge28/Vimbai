# Ownership

This file owns the proposed specification for migration stage and compatibility failure observation within repository engineering and governance. Exact planned owner-local path: `.github/workflows/docs/recovery/migration_failure.md`; master anchor `.github/workflows/WORKFLOWS-DESIGN.md:1925`. The contract is an engineering design, not adopted policy, real authorization or current implemented behavior.

# Does not own

This file does not own actual repository administration, workflow execution, release publication, governance approval, permission grants or operational execution; the repository owner and relevant service provide authoritative results.

# Invariants

- Migration failure before or after durable handoff distinct; no data mutation.
- Retain exact subject identity and revision, scope, evidence provenance and outcome kind as independently verifiable fields. Do not infer success from descriptor presence alone.

# Integration

```text
pinned repository snapshot and owner-attributed observations
    ↓
migration stage and compatibility failure observation
    ↓
engineering reviewer or approved tool evaluating result
```

Input and output records carry declared owner scope, referenced edition and completeness. A review finding is not authority to mutate source or perform effects.

# Scalability

No semantic limit is imposed on valid migration stage and compatibility failure observation records. Apply configured page and work budgets, preserve original scope and revision during continuation, and distinguish partial result from complete observation.

# Determinism

Pin the input identity, explicit effective edition and observation cut before resolving `migration_ref`. Stable identity ordering and typed result comparison must not depend on arrival order. Keep historical revisions; do not overwrite a prior result with different scope or revision.

# Resource safety

Inspect only required scoped metadata, using classified and redacted references for sensitive records. No changes to repository, credentials, active workflow state or deployment occur. Bound temporary work and release resources on cancellation while preserving exact prior evidence and explicit incomplete status.

# Errors

Report malformed reference, scope mismatch, incompatible revision, incomplete observation, unresolved conflict and unavailable owner outcome separately. The mismatch defined above is a typed finding; do not convert failure, missing or unknown into success.

# Serialization

A versioned envelope carries `migration_ref, source_snapshot_ref, target_revision, failure_ref` plus source revision, evidence attribution and outcome kind. Immutable identities and actual digests bind precise artifacts. Absent, null, Unknown, NotRun, Blocked, Failed and independently confirmed result states remain distinct.

# Testing

Proposed synthetic acceptance EXT141-359 (NotRun): Source snapshot intact, target outcome unknown; retain both refs. Evaluate exact scoped records and compare resulting status and historical evidence, not merely counters or names. The fixture descriptor does not execute operations, grant permission or establish current qualification.

---

## Reconciled verification requirements

> Merged unchanged from the former `docs/trust-ci/` companion. These requirements add to those above and do not change an active workflow.

## migration failure

**Batch 077 implementation handoff reconciliation.** Require exact migration plan receipts, isolated restore, and writer fences before considering shared state safe. See [operation contracts](../../../../review/BATCH-077-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-077-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 063 implementation handoff reconciliation.** Readiness uses frozen app/backend/artifact evidence; database conformance or prior artifact alone does not prove semantic import and cutover. See [operation contracts](../../../../review/BATCH-063-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-063-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 75. Expanded nested documentation structure](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/WORKFLOWS-DESIGN.md#L1925) · Git blob e02ac5c90345f3a8b3191e0272b63d48482ba996. [Reconciled master](../../WORKFLOWS-DESIGN.md) · [Implementation and non-regression gates](../../../../review/BATCH-040-IMPLEMENTATION-GATES.md).

### Required behavior

Keep original source and staged target separately; verify persisted migration phase and owner evidence before choosing response

### Existing behavior and boundary

Pinned production CD contains a deployment skip when kubeconfig is absent. A non-failing run under such a branch is not a rollout, nor proof of candidate provenance or a rollback qualification. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/cd-production.yml#L61).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

### Acceptance fixture and rejection

Partial target cannot replace active source; unknown phase stops further writes

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


### Batch 102 readiness rider: Checkpoint and schema rollback

[Review scope](../../../../review/BATCH-102-RELEASE-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this release packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Migration owner retains committed chunk identities and prior cut; reader rollback distinct from DDL rollback.

**Typed input and preconditions:** MigrationOpId, ChunkDigest, OriginalCut, TargetReceipt, PostCutChanges.

**Required result:** Resume sealed verified chunks using original identity; prefer compatible hold/roll-forward for post-cut data.

**Failure/no-effect boundary:** Unknown completion cannot lead to fresh destructive actions or archive overwrite.

**Acceptance cases (NotRun):**

- B102-16-A: Chunk commits but acknowledgement lost; original witness resolved.
- B102-16-B: Older prefix readable but new durable data incompatible with old writer; keep read-only hold.
