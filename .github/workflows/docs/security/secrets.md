# Ownership

This file owns the proposed design and review decision for workflow consumption boundary for approved credential references, distinct from repository-wide inventory. Exact owner-local master path: [`.github/workflows/WORKFLOWS-DESIGN.md`](../../WORKFLOWS-DESIGN.md#L1898) line 1898; relevant governing passages lines 1392–1459, 1967–1998. Master SHA-256 `7b9d13c66e2cc58523a3e7d87f962f3086ad7f4337271325f4e43a46602fcad2`. Existing [owner contract](../../../security/SECURITY-CONTRACT.md) SHA-256 `cc5fe5e7efdf976a824d5092b14f1c4c06427dcf453fe8af426786e2e6e6640a` owns aggregate evidence only. The exact leaf decision scope is distinct.

**Status: Proposed, pending explicit owner approval.** This file is not an adopted governance rule, provider configuration, legal determination, current permission or executed operational procedure. It will not be used as independent authorization.

# Does not own

This file does not own actual repository administration, third-party/provider settings, credential values or procedures, workflow execution, release publication, runtime security, financial records, grants, legal interpretation, or any live operational effect. Security/repository and financial/application authority remain separate. Existing authoritative owners must independently approve and supply outcomes.

# Invariants

- Propose job-specific least privilege, trust-separated environments and approved purpose-bound credential references. Untrusted PR code is ineligible for production credential scope; secrets must stay outside source/manifests/logs/caches/artifacts. Provider-supported short-lived identities preferred; unknown capability does not justify broad fallback.
- Record intended scope and actual provider/owner observation separately; absence of a scoped and qualified record is not success, approval or permission.
- Preserve immutable source identity, original intent/evidence references and approval status. A design draft or successful unrelated outcome cannot qualify a protected action.
- Actual proposal adoption requires owner/security approves concrete workflow permission/credential matrix and provider settings separately.

# Integration

```text
pinned repository or provider evidence and proposed owner scope
    ↓
workflow consumption boundary for approved credential references, distinct from repository-wide inventory
    ↓
authorized reviewer or independent qualifier (no operational execution)
```

Input is a declared scoped decision descriptor and supplied evidence references; output is proposed decision, exact scope mismatch, missing evidence, or a separately observed owner decision reference. This design neither creates permission nor carries out the referenced action.

# Scalability

No semantic limit is imposed on legitimate scoped decision and evidence reference counts. Bound processing by configurable engineering resource budgets with explicit continuation or partial status. Do not omit protection or review evidence to fit a budget; defer instead.

# Determinism

Pin exact repository revision, owner-supplied decision descriptor edition, applicable scope, artifact/subject identity and evidence provenance. Repeated equivalent input yields equivalent proposed qualification; source or target changes require requalification. No ambient configuration, unstated authority or time-dependent assumption is inferred.

# Resource safety

Eventual implementation must preserve least privilege, private and sovereign data boundaries, and use synthetic isolated tests. This draft contains no real credentials, private report contents, production data or live provider settings. Respect cancellation and explicit incomplete status; no protected action is performed.

# Errors

Classify unsupported or missing evidence, scope mismatch, unverified authority, incompatible artifact/revision, stale or incomplete observation and resource exhaustion as distinct non-success outcomes. Preserve affected identity and no actual operation may be inferred or retried from a draft.

# Serialization

Use versioned typed descriptors; role-specific fields: workflow_revision, job_ref, input_trust_ref, environment_ref, credential_scope_ref, approval_ref, provider_observation_ref. Record explicit proposal/owner adoption state, provenance, scope and observed result independently. Unknown, absent and explicit negative results differ. No credential values, reporter identities, private payloads or actual secret procedures enter repository metadata.

# Testing

**Proposed; NotRun.** GOV146-workflows-docs-security-secrets: A PR verification job has passing tests but its credential descriptor is production-scoped; workflow trust qualification remains incompatible. Repeat with identical pinned synthetic inputs, compare exact scoped decision state, and record NotRun/Blocked/Failed/Pass as separate evidence categories. No provider operation, legal review, runtime test, owner approval or current control effectiveness is claimed.

---

## Reconciled verification requirements

> Merged unchanged from the former `docs/trust-ci/` companion. These requirements add to those above and do not change an active workflow.

## secrets

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 75. Expanded nested documentation structure](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/WORKFLOWS-DESIGN.md#L1898) · Git blob e02ac5c90345f3a8b3191e0272b63d48482ba996. [Reconciled master](../../WORKFLOWS-DESIGN.md) · [Implementation and non-regression gates](../../../../review/BATCH-040-IMPLEMENTATION-GATES.md).

### Required behavior

Grant only scoped volatile credential references to approved jobs; logs/evidence never include secret values

### Existing behavior and boundary

Pinned production CD contains a deployment skip when kubeconfig is absent. A non-failing run under such a branch is not a rollout, nor proof of candidate provenance or a rollback qualification. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/cd-production.yml#L61).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

### Acceptance fixture and rejection

Synthetic secret marker is excluded from outputs and untrusted jobs receive no credential reference

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.
