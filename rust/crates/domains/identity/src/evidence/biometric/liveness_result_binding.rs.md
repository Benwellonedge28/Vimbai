# Ownership

This file owns the proposed descriptive domain identity interface at src/evidence/biometric/liveness_result_binding.rs, exact revised master rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md line 578; master bytes verified f92f21c4bca020860b7ecc05f7cb6133a3fa2a87. OpaqueLivenessObservationRef {evidence_descriptor_ref, claim_scope_ref, attributed_owner_result_ref?, reported_state}

# Does not own

No actual identity information, biometric content or measurement, recognition/matching, liveness method, credential, verification procedure, real evidence handling, permission decision, legal authority, notification, privacy processing, mutation or runtime operation. External owner components remain authoritative; Domain Identity owns descriptor meaning only.

# Invariants

- A reference to an external owner-defined observation is not a test, liveness detector, measurement, method, proof, or actual person authentication. Missing outcome stays Unknown, with no trust implication.
- Owner-attributed outcomes remain scoped to their exact reference, edition and claim context; unknown evidence cannot become successful verification.
- This is documentary design, not an implementation or execution claim.

# Integration

```text
fictional owner-attributed scope and reference label
    ↓
liveness_result_binding descriptive domain interface
    ↓
design evidence reviewer
```

No actual provider call or real content is processed.

# Scalability

No semantic limit is imposed on the number of scope-qualified reference or observation descriptions. Runtime/Database retains physical resource governance; a documentary interface does not consume actual evidence resources.

# Determinism

Identical synthetic descriptors, kinds, editions, scopes and attributed statuses have the same documentary meaning. Missing, Unknown, NotRun and owner-reported outcomes remain distinct; no conclusion is inferred by equal display label.

# Resource safety

Use only inert invented labels; no real person, biometric data/template/measurement, personal record, credential, actual assessment, private content, live network, collection, access or operation is supplied. No storage, disclosure, processing or deletion occurs.

# Errors

Absent source attribution, mismatched scope or edition, missing observation or unsupported descriptor kind remains explicit unresolved state. A reported negative owner outcome stays scoped and attributed rather than a new determination.

# Serialization

Proposed illustrative fields in Ownership carry reference labels and declared status only, preserving absent versus Unknown and scope/edition. No real biometric/evidence data, credentials, wire or persistence structure is defined.

# Testing

Proposed synthetic case ID145-7534 — NotRun: Mock observation O1 names fictional scope K1 but result NotRun; K2 has unrelated owner result label. O1 remains NotRun. No actual liveness inference or procedure. Any child-path closure is a separate documentary check, not executed implementation or evidence handling.
