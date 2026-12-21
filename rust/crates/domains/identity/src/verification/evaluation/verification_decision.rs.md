# Ownership

This file owns the proposed typed design of `verification_decision` at `src/verification/evaluation/verification_decision.rs`. Exact revised master `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 707, bytes verified f92f21c4bca020860b7ecc05f7cb6133a3fa2a87. VerificationDecisionObservation {case_ref, requirement_set_edition, assessed_claim_scope_ref, attributed_owner_outcome_label, evidence_ref?}

# Does not own

No actual records, personal attributes, evidence contents, credential material, identity proof mechanism, cryptographic operation, legal determination, permission/authority decision, active configuration, database mutation, disclosure or runtime operation is owned. Domain Identity describes economic identity semantics; authoritative providers, Security, Compliance and other components retain their responsibilities.

# Invariants

- Owner decision descriptors Verified/Partial/Rejected/Indeterminate/Unknown remain distinct and claim-scoped, no decision engine implemented.
- Typed reference kinds/editions and claimed scope remain attributed; absent owner result stays explicit Unknown or NotRun.
- A design contract does not implement, execute or independently qualify runtime behavior.

# Integration

```text
fictional typed requirement, claim or owner-observation reference
    ↓
verification_decision proposed descriptive domain identity interface
    ↓
design verification and evidence consumer
```

Only abstract metadata references are represented; no real data, operation or authority handoff occurs.

# Scalability

No semantic limit is imposed on the number of scoped `verification_decision` reference entries. Resource governance and actual execution belong to Runtime/Database and existing owner interfaces.

# Determinism

Identical synthetic metadata and reported state preserve owner/edition/scope semantics. Distinct declared scope, missing observations, Unknown, NotRun and reported outcomes remain distinguishable rather than merged by display label.

# Resource safety

Use fictional inert descriptors only, with no real identity records, evidence, credential details, secure operations, actual permission checks, personal data, queries, live endpoints or external communications.

# Errors

An unmatched owner, edition or scope, missing evidence or unreported status remains a separately visible unresolved description. Owner-reported negatives remain attributed, not converted into a new decision or authority.

# Serialization

The illustrative typed fields stated in Ownership describe reference kinds, declared scopes, owner attribution and reported statuses. Preserve absent versus Unknown. No actual data serialization, credential format, provider protocol, wire or persistence mechanism is defined.

# Testing

Proposed synthetic case `ID143-8257` — NotRun: Mock C1 result Verified K1, K2 unassessed. K2 remains Unknown and no permission follows. This case specifies the abstract interface and state distinction only; actual operations and runtime evidence remain NotRun.
