> **Do not create this Rust file.** It comes from the earlier identity design. [`lifecycle/transitions/activation.rs`](transitions/activation.rs.md) does this job and must also meet the requirements below.

# Ownership

This file owns the proposed typed domain identity reference interface of `activation` at `src/lifecycle/activation.rs`. Exact architecture: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 4813; pinned master verified against f92f21c. ActivationObservation {record_descriptor_ref, requested_stage, owner_result_ref?, reported_state}

# Does not own

No actual identity records, personal attributes or identifiers, credentials, evidence contents, legal determinations, permission decisions, access, disclosure, actual matching, record mutation, active configuration or live operations. Domain Identity owns economic descriptor meaning; authoritative owners retain decisions and actual behavior.

# Invariants

- Activation request, reported active state and eligibility are independent; no actual activation/authorization mechanism.
- Typed references retain owner, edition and scope; absent or Unknown evidence is not a favorable or adverse finding.
- Design presence is not runtime implementation or execution evidence.

# Integration

```text
fictional owner-attributed scope-qualified reference metadata
    ↓
activation domain identity descriptive interface
    ↓
design evidence-review consumer
```

No real record content or effect-producing operation is defined.

# Scalability

No semantic limit is imposed on the number of scoped `activation` descriptions. Runtime and Database remain authoritative for actual capacity and resource isolation.

# Determinism

Equal synthetic metadata and owner-reported states retain meaning. Different kinds, editions or scopes cannot collapse by matching display labels; absent, Unknown and explicit reported states remain distinct.

# Resource safety

Only invented metadata labels and schema-kind descriptions are permitted. No real personal data or records, actual identifiers or evidence, secrets, network endpoints, live operations, actual privacy actions or authority processing.

# Errors

Missing owner attribution, mismatched scope or edition, absent result or unsupported descriptor kind remains unresolved. Owner-reported negative outcome remains attributed rather than reinterpreted as an identity decision or grant.

# Serialization

The illustrative typed reference/state fields in Ownership describe metadata only. Preserve owner, kind, scope and edition, differentiating absent and Unknown. No actual personal-data schema, evidence payload, credential format, wire or storage mechanism.

# Testing

Proposed synthetic case `ID142C-7874` — NotRun: Mock R1 requested active, owner result NotRun; R2 reported Active. Neither grants rights. The test qualifies only abstract metadata meaning; no real operation or implementation test is performed.
