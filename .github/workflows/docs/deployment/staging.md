# Ownership

This file owns the proposed specification for staging candidate and verification observations within repository engineering and governance. Exact planned owner-local path: `.github/workflows/docs/deployment/staging.md`; master anchor `.github/workflows/WORKFLOWS-DESIGN.md:1919`. The contract is an engineering design, not adopted policy, real authorization or current implemented behavior.

# Does not own

This file does not own actual repository administration, workflow execution, release publication, governance approval, permission grants or operational execution; the repository owner and relevant service provide authoritative results.

# Invariants

- Staging results scoped to staging not production qualification.
- Retain exact subject identity and revision, scope, evidence provenance and outcome kind as independently verifiable fields. Do not infer success from descriptor presence alone.

# Integration

```text
pinned repository snapshot and owner-attributed observations
    ↓
staging candidate and verification observations
    ↓
engineering reviewer or approved tool evaluating result
```

Input and output records carry declared owner scope, referenced edition and completeness. A review finding is not authority to mutate source or perform effects.

# Scalability

No semantic limit is imposed on valid staging candidate and verification observations records. Apply configured page and work budgets, preserve original scope and revision during continuation, and distinguish partial result from complete observation.

# Determinism

Pin the input identity, explicit effective edition and observation cut before resolving `artifact_digest`. Stable identity ordering and typed result comparison must not depend on arrival order. Keep historical revisions; do not overwrite a prior result with different scope or revision.

# Resource safety

Inspect only required scoped metadata, using classified and redacted references for sensitive records. No changes to repository, credentials, active workflow state or deployment occur. Bound temporary work and release resources on cancellation while preserving exact prior evidence and explicit incomplete status.

# Errors

Report malformed reference, scope mismatch, incompatible revision, incomplete observation, unresolved conflict and unavailable owner outcome separately. The mismatch defined above is a typed finding; do not convert failure, missing or unknown into success.

# Serialization

A versioned envelope carries `artifact_digest, staging_profile_ref, test_result_refs` plus source revision, evidence attribution and outcome kind. Immutable identities and actual digests bind precise artifacts. Absent, null, Unknown, NotRun, Blocked, Failed and independently confirmed result states remain distinct.

# Testing

Proposed synthetic acceptance EXT141-352 (NotRun): Staging Pass, production NotRun; separate. Evaluate exact scoped records and compare resulting status and historical evidence, not merely counters or names. The fixture descriptor does not execute operations, grant permission or establish current qualification.

---

## Reconciled verification requirements

> Merged unchanged from the former `docs/trust-ci/` companion. These requirements add to those above and do not change an active workflow.

## staging

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 75. Expanded nested documentation structure](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/WORKFLOWS-DESIGN.md#L1919) · Git blob e02ac5c90345f3a8b3191e0272b63d48482ba996. [Reconciled master](../../WORKFLOWS-DESIGN.md) · [Implementation and non-regression gates](../../../../review/BATCH-040-IMPLEMENTATION-GATES.md).

### Required behavior

Deploy exact approved staging candidate and gather scoped post-deployment evidence; separate staging from production approval

### Existing behavior and boundary

Pinned production CD contains a deployment skip when kubeconfig is absent. A non-failing run under such a branch is not a rollout, nor proof of candidate provenance or a rollback qualification. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/cd-production.yml#L61).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

### Acceptance fixture and rejection

Staging success does not authorize production; actual staging digest mismatch stops

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


### Batch 102 readiness rider: Staging evidence not production inheritance

[Review scope](../../../../review/BATCH-102-RELEASE-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this release packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Staging qualifies its actual scope, configuration and exact artifact.

**Typed input and preconditions:** StageScope, ArtifactDigest, StageSchemaRev, RuntimeReceipts.

**Required result:** Retain independently observed stage evidence tied to exact digest and compatible environment.

**Failure/no-effect boundary:** Different production config or schema needs its own owner proof.

**Acceptance cases (NotRun):**

- B102-14-A: Staging import plus runtime exact-cents witness qualifies staging only.
- B102-14-B: Same image but different schema/read mode: production hold.
