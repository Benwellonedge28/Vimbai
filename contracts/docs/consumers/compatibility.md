# Ownership

This file owns the proposed specification for consumer version negotiation record and declared migration reference within contract architecture. Exact planned owner-local path: `contracts/docs/consumers/compatibility.md`; master anchor `contracts/CONTRACTS-DESIGN.md:2560`. The contract is an engineering design, not adopted policy, real authorization or current implemented behavior.

# Does not own

This file does not own domain implementation, service operation, ledger arithmetic, certification authority or external actions; named source owners supply actual behavior and qualified results.

# Invariants

- Unsupported mandatory feature must remain explicit; no implicit downgrade changing meaning.
- Retain exact subject identity and revision, scope, evidence provenance and outcome kind as independently verifiable fields. Do not infer success from descriptor presence alone.

# Integration

```text
versioned authoritative contract descriptor and synthetic consumer/provider observations
    ↓
consumer version negotiation record and declared migration reference
    ↓
compatibility/conformance reviewer
```

Input and output records carry declared owner scope, referenced edition and completeness. A review finding is not authority to mutate source or perform effects.

# Scalability

No semantic limit is imposed on valid consumer version negotiation record and declared migration reference records. Apply configured page and work budgets, preserve original scope and revision during continuation, and distinguish partial result from complete observation.

# Determinism

Pin the input identity, explicit effective edition and observation cut before resolving `consumer_ref`. Stable identity ordering and typed result comparison must not depend on arrival order. Keep historical revisions; do not overwrite a prior result with different scope or revision.

# Resource safety

Use inert synthetic fixtures, bounded descriptor comparison and redacted references; no customer payloads, financial effects or actual provider interaction. Bound temporary work and release resources on cancellation while preserving exact prior evidence and explicit incomplete status.

# Errors

Report malformed reference, scope mismatch, incompatible revision, incomplete observation, unresolved conflict and unavailable owner outcome separately. The mismatch defined above is a typed finding; do not convert failure, missing or unknown into success.

# Serialization

A versioned envelope carries `consumer_ref, supported_versions, offered_version, compatibility_result` plus source revision, evidence attribution and outcome kind. Immutable identities and actual digests bind precise artifacts. Absent, null, Unknown, NotRun, Blocked, Failed and independently confirmed result states remain distinct.

# Testing

Proposed synthetic acceptance EXT141-954 (NotRun): A v2 exact-money field cannot be represented in v1, report Unsupported instead of rounding. Evaluate exact scoped records and compare resulting status and historical evidence, not merely counters or names. The fixture descriptor does not execute operations, grant permission or establish current qualification.
