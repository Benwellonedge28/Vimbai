> **Do not create this Rust file.** It comes from the earlier identity design. [`privacy/processing_purpose_reference.rs`](processing_purpose_reference.rs.md) does this job and must also meet the requirements below.

# Ownership

This file owns the proposed typed domain identity reference interface of `processing_purpose` at `src/privacy/processing_purpose.rs`. Exact architecture: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 4354; pinned master verified against f92f21c. ProcessingPurposeDescriptor {purpose_kind_ref, definition_edition, declared_scope_ref, owner_attribution_ref?}

# Does not own

No actual identity records, personal attributes or identifiers, credentials, evidence contents, legal determinations, permission decisions, access, disclosure, actual matching, record mutation, active configuration or live operations. Domain Identity owns economic descriptor meaning; authoritative owners retain decisions and actual behavior.

# Invariants

- Purpose metadata does not establish lawful basis, consent or approved processing; no operation may be inferred.
- Typed references retain owner, edition and scope; absent or Unknown evidence is not a favorable or adverse finding.
- Design presence is not runtime implementation or execution evidence.

# Integration

```text
fictional owner-attributed scope-qualified reference metadata
    ↓
processing_purpose domain identity descriptive interface
    ↓
design evidence-review consumer
```

No real record content or effect-producing operation is defined.

# Scalability

No semantic limit is imposed on the number of scoped `processing_purpose` descriptions. Runtime and Database remain authoritative for actual capacity and resource isolation.

# Determinism

Equal synthetic metadata and owner-reported states retain meaning. Different kinds, editions or scopes cannot collapse by matching display labels; absent, Unknown and explicit reported states remain distinct.

# Resource safety

Only invented metadata labels and schema-kind descriptions are permitted. No real personal data or records, actual identifiers or evidence, secrets, network endpoints, live operations, actual privacy actions or authority processing.

# Errors

Missing owner attribution, mismatched scope or edition, absent result or unsupported descriptor kind remains unresolved. Owner-reported negative outcome remains attributed rather than reinterpreted as an identity decision or grant.

# Serialization

The illustrative typed reference/state fields in Ownership describe metadata only. Preserve owner, kind, scope and edition, differentiating absent and Unknown. No actual personal-data schema, evidence payload, credential format, wire or storage mechanism.

# Testing

Proposed synthetic case `ID142C-8033` — NotRun: Mock purpose P1 analytics vs P2 account operation have distinct kinds; no permission inferred. The test qualifies only abstract metadata meaning; no real operation or implementation test is performed.
