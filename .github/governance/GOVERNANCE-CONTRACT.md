# Ownership

This file owns the proposed specification for versioned repository governance descriptor and reviewed scope reference within repository engineering and governance. Exact planned owner-local path: `.github/governance/GOVERNANCE-CONTRACT.md`; master anchor `.github/GITHUB-DESIGN.md:648`. The contract is an engineering design, not adopted policy, real authorization or current implemented behavior.

# Does not own

This file does not own actual repository administration, workflow execution, release publication, governance approval, permission grants or operational execution; the repository owner and relevant service provide authoritative results.

# Invariants

- Governance descriptor stores supplied owner-approved rules; never creates policy, entitlement or permission.
- Retain exact subject identity and revision, scope, evidence provenance and outcome kind as independently verifiable fields. Do not infer success from descriptor presence alone.

# Integration

```text
pinned repository snapshot and owner-attributed observations
    ↓
versioned repository governance descriptor and reviewed scope reference
    ↓
engineering reviewer or approved tool evaluating result
```

Input and output records carry declared owner scope, referenced edition and completeness. A review finding is not authority to mutate source or perform effects.

# Scalability

No semantic limit is imposed on valid versioned repository governance descriptor and reviewed scope reference records. Apply configured page and work budgets, preserve original scope and revision during continuation, and distinguish partial result from complete observation.

# Determinism

Pin the input identity, explicit effective edition and observation cut before resolving `governance_ref`. Stable identity ordering and typed result comparison must not depend on arrival order. Keep historical revisions; do not overwrite a prior result with different scope or revision.

# Resource safety

Inspect only required scoped metadata, using classified and redacted references for sensitive records. No changes to repository, credentials, active workflow state or deployment occur. Bound temporary work and release resources on cancellation while preserving exact prior evidence and explicit incomplete status.

# Errors

Report malformed reference, scope mismatch, incompatible revision, incomplete observation, unresolved conflict and unavailable owner outcome separately. The mismatch defined above is a typed finding; do not convert failure, missing or unknown into success.

# Serialization

A versioned envelope carries `governance_ref, effective_edition, reviewed_scope_ref, decision_ref` plus source revision, evidence attribution and outcome kind. Immutable identities and actual digests bind precise artifacts. Absent, null, Unknown, NotRun, Blocked, Failed and independently confirmed result states remain distinct.

# Testing

Proposed synthetic acceptance EXT141-191 (NotRun): Draft governance revision proposed without approval; historical approved version unchanged. Evaluate exact scoped records and compare resulting status and historical evidence, not merely counters or names. The fixture descriptor does not execute operations, grant permission or establish current qualification.
