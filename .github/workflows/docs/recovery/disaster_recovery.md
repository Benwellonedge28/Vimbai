# Ownership

This file owns the proposed specification for disaster recovery evidence and restore outcome contract within repository engineering and governance. Exact planned owner-local path: `.github/workflows/docs/recovery/disaster_recovery.md`; master anchor `.github/workflows/WORKFLOWS-DESIGN.md:1927`. The contract is an engineering design, not adopted policy, real authorization or current implemented behavior.

# Does not own

This file does not own actual repository administration, workflow execution, release publication, governance approval, permission grants or operational execution; the repository owner and relevant service provide authoritative results.

# Invariants

- Backup existence is not recoverability; require isolated restore evidence.
- Retain exact subject identity and revision, scope, evidence provenance and outcome kind as independently verifiable fields. Do not infer success from descriptor presence alone.

# Integration

```text
pinned repository snapshot and owner-attributed observations
    ↓
disaster recovery evidence and restore outcome contract
    ↓
engineering reviewer or approved tool evaluating result
```

Input and output records carry declared owner scope, referenced edition and completeness. A review finding is not authority to mutate source or perform effects.

# Scalability

No semantic limit is imposed on valid disaster recovery evidence and restore outcome contract records. Apply configured page and work budgets, preserve original scope and revision during continuation, and distinguish partial result from complete observation.

# Determinism

Pin the input identity, explicit effective edition and observation cut before resolving `backup_digest`. Stable identity ordering and typed result comparison must not depend on arrival order. Keep historical revisions; do not overwrite a prior result with different scope or revision.

# Resource safety

Inspect only required scoped metadata, using classified and redacted references for sensitive records. No changes to repository, credentials, active workflow state or deployment occur. Bound temporary work and release resources on cancellation while preserving exact prior evidence and explicit incomplete status.

# Errors

Report malformed reference, scope mismatch, incompatible revision, incomplete observation, unresolved conflict and unavailable owner outcome separately. The mismatch defined above is a typed finding; do not convert failure, missing or unknown into success.

# Serialization

A versioned envelope carries `backup_digest, restore_profile_ref, verification_ref, result_ref` plus source revision, evidence attribution and outcome kind. Immutable identities and actual digests bind precise artifacts. Absent, null, Unknown, NotRun, Blocked, Failed and independently confirmed result states remain distinct.

# Testing

Proposed synthetic acceptance EXT141-357 (NotRun): Hash verifies backup but restore NotRun; not recovery-ready. Evaluate exact scoped records and compare resulting status and historical evidence, not merely counters or names. The fixture descriptor does not execute operations, grant permission or establish current qualification.

---

## Reconciled verification requirements

> Merged unchanged from the former `docs/trust-ci/` companion. These requirements add to those above and do not change an active workflow.

## disaster recovery

**Batch 077 implementation handoff reconciliation.** Data recovery is a separate operation with byte integrity, isolated restore and explicit committed-loss boundaries, not automatic rollback. See [operation contracts](../../../../review/BATCH-077-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-077-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 75. Expanded nested documentation structure](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/WORKFLOWS-DESIGN.md#L1927) · Git blob e02ac5c90345f3a8b3191e0272b63d48482ba996. [Reconciled master](../../WORKFLOWS-DESIGN.md) · [Implementation and non-regression gates](../../../../review/BATCH-040-IMPLEMENTATION-GATES.md).

### Required behavior

Verify immutable backup cut, independent anchor, isolated readback and authorized publication receipt

### Existing behavior and boundary

Pinned production CD contains a deployment skip when kubeconfig is absent. A non-failing run under such a branch is not a rollout, nor proof of candidate provenance or a rollback qualification. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/cd-production.yml#L61).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

### Acceptance fixture and rejection

Correct archive signature with mismatched restored scope blocks publish

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


### Batch 102 readiness rider: Recovery target evidence

[Review scope](../../../../review/BATCH-102-RELEASE-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this release packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Recovery operator verifies approved per-environment RPO/RTO and actual receipt coverage rather than invented times.

**Typed input and preconditions:** RestoreCut, LastKnownDurableCut, RecoveryStarted, RecoveryWitness, ObjectiveRev.

**Required result:** Measure loss bound from authoritative cuts and elapsed time from isolated recovery witness.

**Failure/no-effect boundary:** Missing clocks or uncovered writes produce Unknown; backup age alone not asserted RPO.

**Acceptance cases (NotRun):**

- B102-19-A: Restore spans exact cut and measured lawful timing, both evaluated independently.
- B102-19-B: Post-cut committed records absent from recovery proof; RPO remains Unknown.
