# Ownership

This file owns the proposed design and review decision for workflow consumption boundary for approved credential references, distinct from repository-wide inventory. Exact owner-local master path: [`.github/workflows/WORKFLOWS-DESIGN.md`](../../WORKFLOWS-DESIGN.md#L1898) line 1898; relevant governing passages lines 1392–1459, 1967–1998. Master SHA-256 `e708b978776f1e554374423b60758b2e857f1552691ce50b271e8b6215c6cfbe`. Existing [owner contract](../../../security/SECURITY-CONTRACT.md) SHA-256 `cc5fe5e7efdf976a824d5092b14f1c4c06427dcf453fe8af426786e2e6e6640a` owns aggregate evidence only. The exact leaf decision scope is distinct.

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
