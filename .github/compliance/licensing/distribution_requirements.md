# Ownership

This file owns the proposed design and review decision for distribution eligibility evidence for a named artifact and target distribution channel. Exact owner-local master path: [`.github/GITHUB-DESIGN.md`](../../GITHUB-DESIGN.md#L2004) line 2004; relevant governing passages lines 1991–2018. Master SHA-256 `bcf2adb139f9ff065607e9e8aece5ba4389eab06e2e28275b2dd8a13771df3e9`. Existing [owner contract](../COMPLIANCE-CONTRACT.md) SHA-256 `fceefae5fcf22b4376ba02708c507f3706d1b3243d6548a2807dbdf5241762ab` owns aggregate evidence only. The exact leaf decision scope is distinct. The pinned [LICENSE](../../../LICENSE) at commit f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 has SHA-256 `18cabc861b0ee11b18ea3465084292f89fe33da9f8b8094905087428ec726c73`. This establishes text identity only; no interpretation, new licence, distribution grant or legal determination is made.

**Status: Proposed, pending explicit owner approval.** This file is not an adopted governance rule, provider configuration, legal determination, current permission or executed operational procedure. It will not be used as independent authorization.

# Does not own

This file does not own actual repository administration, third-party/provider settings, credential values or procedures, workflow execution, release publication, runtime security, financial records, grants, legal interpretation, or any live operational effect. Security/repository and financial/application authority remain separate. Existing authoritative owners must independently approve and supply outcomes.

# Invariants

- Propose that distribution remain ineligible until the exact artifact digest has an independently reviewed licence/attribution inventory and any channel-specific distribution obligations are recorded by the authorized owner. A missing or unresolved obligation blocks publication, not the engineering build itself; no obligation or which licence applies is inferred.
- Record intended scope and actual provider/owner observation separately; absence of a scoped and qualified record is not success, approval or permission.
- Preserve immutable source identity, original intent/evidence references and approval status. A design draft or successful unrelated outcome cannot qualify a protected action.
- Actual proposal adoption requires authoritative legal/rights owner must validate obligations and approve distribution scope.

# Integration

```text
pinned repository or provider evidence and proposed owner scope
    ↓
distribution eligibility evidence for a named artifact and target distribution channel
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

Use versioned typed descriptors; role-specific fields: artifact_digest, distribution_channel_ref, licence_inventory_ref, attribution_ref, obligation_review_ref, review_status. Record explicit proposal/owner adoption state, provenance, scope and observed result independently. Unknown, absent and explicit negative results differ. No credential values, reporter identities, private payloads or actual secret procedures enter repository metadata.

# Testing

**Proposed; NotRun.** GOV146-compliance-licensing-distribution_requirements: Artifact A has complete reviewed inventory for private test channel C1; promotion to C2 without a matching obligation review stays unresolved, despite identical bytes. Repeat with identical pinned synthetic inputs, compare exact scoped decision state, and record NotRun/Blocked/Failed/Pass as separate evidence categories. No provider operation, legal review, runtime test, owner approval or current control effectiveness is claimed.
