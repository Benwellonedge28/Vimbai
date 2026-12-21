# Ownership

This file owns the proposed design and review decision for repository data-class admission policy and independent intake evidence. Exact owner-local master path: [`.github/GITHUB-DESIGN.md`](../../GITHUB-DESIGN.md#L2006) line 2006; relevant governing passages lines 2019–2039. Master SHA-256 `bcf2adb139f9ff065607e9e8aece5ba4389eab06e2e28275b2dd8a13771df3e9`. Existing [owner contract](../COMPLIANCE-CONTRACT.md) SHA-256 `fceefae5fcf22b4376ba02708c507f3706d1b3243d6548a2807dbdf5241762ab` owns aggregate evidence only. The exact leaf decision scope is distinct.

**Status: Proposed, pending explicit owner approval.** This file is not an adopted governance rule, provider configuration, legal determination, current permission or executed operational procedure. It will not be used as independent authorization.

# Does not own

This file does not own actual repository administration, third-party/provider settings, credential values or procedures, workflow execution, release publication, runtime security, financial records, grants, legal interpretation, or any live operational effect. Security/repository and financial/application authority remain separate. Existing authoritative owners must independently approve and supply outcomes.

# Invariants

- Propose synthetic fixtures and minimum necessary metadata by default; keep production financial data, credentials, confidential incident material and unnecessary personal identifiers outside Git, logs and CI artifacts. Require explicit data-owner review for any exceptional non-synthetic input, with scope, expiry and redaction evidence.
- Record intended scope and actual provider/owner observation separately; absence of a scoped and qualified record is not success, approval or permission.
- Preserve immutable source identity, original intent/evidence references and approval status. A design draft or successful unrelated outcome cannot qualify a protected action.
- Actual proposal adoption requires owner approves allowed data classes, exceptional intake authority, and sovereign storage scope.

# Integration

```text
pinned repository or provider evidence and proposed owner scope
    ↓
repository data-class admission policy and independent intake evidence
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

Use versioned typed descriptors; role-specific fields: content_class, source_owner_ref, artifact_ref, intake_scope, redaction_review_ref, approved_purpose_ref. Record explicit proposal/owner adoption state, provenance, scope and observed result independently. Unknown, absent and explicit negative results differ. No credential values, reporter identities, private payloads or actual secret procedures enter repository metadata.

# Testing

**Proposed; NotRun.** GOV146-compliance-privacy-repository_data_policy: Synthetic fixture F with approved scope and private Book export P without authorization are distinct; P is ineligible even if tests could use it. Repeat with identical pinned synthetic inputs, compare exact scoped decision state, and record NotRun/Blocked/Failed/Pass as separate evidence categories. No provider operation, legal review, runtime test, owner approval or current control effectiveness is claimed.
