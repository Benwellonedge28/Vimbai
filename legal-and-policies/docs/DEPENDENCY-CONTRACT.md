# Ownership

This file owns the proposed specification for legal documentation dependency references to authority, jurisdiction and consuming services within legal-and-policies. Exact planned owner-local path: `legal-and-policies/docs/DEPENDENCY-CONTRACT.md`; master anchor `legal-and-policies/LEGAL-AND-POLICIES-DESIGN.md:2989`. The contract is an engineering design, not adopted policy, real authorization or current implemented behavior.

# Does not own

This file does not own legal advice, legally binding terms, actual authority grants, legal applicability determination, publication or regulatory permission; external qualified reviewers and authoritative domain owners supply the real outcomes.

# Invariants

- Unknown owner or dependency cannot be replaced by other Book defaults.
- Retain exact subject identity and revision, scope, evidence provenance and outcome kind as independently verifiable fields. Do not infer success from descriptor presence alone.

# Integration

```text
versioned document scope and independent review evidence
    ↓
legal documentation dependency references to authority, jurisdiction and consuming services
    ↓
document resolver or synthetic qualification reviewer
```

Input and output records carry declared owner scope, referenced edition and completeness. A review finding is not authority to mutate source or perform effects.

# Scalability

No semantic limit is imposed on valid legal documentation dependency references to authority, jurisdiction and consuming services records. Apply configured page and work budgets, preserve original scope and revision during continuation, and distinguish partial result from complete observation.

# Determinism

Pin the input identity, explicit effective edition and observation cut before resolving `document_ref`. Stable identity ordering and typed result comparison must not depend on arrival order. Keep historical revisions; do not overwrite a prior result with different scope or revision.

# Resource safety

Process minimal opaque document/evidence references; do not include customer records, secrets or personal data. No disclosure, deletion, publication or actual legal decision occurs. Bound temporary work and release resources on cancellation while preserving exact prior evidence and explicit incomplete status.

# Errors

Report malformed reference, scope mismatch, incompatible revision, incomplete observation, unresolved conflict and unavailable owner outcome separately. The mismatch defined above is a typed finding; do not convert failure, missing or unknown into success.

# Serialization

A versioned envelope carries `document_ref, dependency_ref, required_version, resolution_status` plus source revision, evidence attribution and outcome kind. Immutable identities and actual digests bind precise artifacts. Absent, null, Unknown, NotRun, Blocked, Failed and independently confirmed result states remain distinct.

# Testing

Proposed synthetic acceptance EXT141-1750 (NotRun): A needed tenancy ref is absent, resolve incomplete rather than global. Evaluate exact scoped records and compare resulting status and historical evidence, not merely counters or names. The fixture descriptor does not execute operations, grant permission or establish current qualification.
