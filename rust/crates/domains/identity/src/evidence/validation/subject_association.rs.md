# Ownership

This file owns the proposed typed domain identity reference interface of `subject_association` at `src/evidence/validation/subject_association.rs`. Exact architecture: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 591; pinned master verified against f92f21c. EvidenceAssociationValidationDescription {evidence_revision_ref, expected_scope_ref, observed_scope_ref, owner_validation_state}

# Does not own

No actual identity records, personal attributes or identifiers, credentials, evidence contents, legal determinations, permission decisions, access, disclosure, actual matching, record mutation, active configuration or live operations. Domain Identity owns economic descriptor meaning; authoritative owners retain decisions and actual behavior.

# Invariants

- Scope comparison distinguishes metadata mismatch, not actual identity finding or fraud.
- Typed references retain owner, edition and scope; absent or Unknown evidence is not a favorable or adverse finding.
- Design presence is not runtime implementation or execution evidence.

# Integration

```text
fictional owner-attributed scope-qualified reference metadata
    ↓
subject_association domain identity descriptive interface
    ↓
design evidence-review consumer
```

No real record content or effect-producing operation is defined.

# Scalability

No semantic limit is imposed on the number of scoped `subject_association` descriptions. Runtime and Database remain authoritative for actual capacity and resource isolation.

# Determinism

Equal synthetic metadata and owner-reported states retain meaning. Different kinds, editions or scopes cannot collapse by matching display labels; absent, Unknown and explicit reported states remain distinct.

# Resource safety

Only invented metadata labels and schema-kind descriptions are permitted. No real personal data or records, actual identifiers or evidence, secrets, network endpoints, live operations, actual privacy actions or authority processing.

# Errors

Missing owner attribution, mismatched scope or edition, absent result or unsupported descriptor kind remains unresolved. Owner-reported negative outcome remains attributed rather than reinterpreted as an identity decision or grant.

# Serialization

The illustrative typed reference/state fields in Ownership describe metadata only. Preserve owner, kind, scope and edition, differentiating absent and Unknown. No actual personal-data schema, evidence payload, credential format, wire or storage mechanism.

# Testing

Proposed synthetic case `ID142C-7591` — NotRun: Mock expected K1 and observed K2 with no owner verdict; unresolved scope mismatch. The test qualifies only abstract metadata meaning; no real operation or implementation test is performed.
