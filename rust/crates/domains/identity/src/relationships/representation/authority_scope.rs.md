> **Do not create this Rust file.** It comes from the earlier identity design. [`relationships/representation/representation_scope.rs`](representation_scope.rs.md) does this job and must also meet the requirements below.

# Ownership

This file owns the abstract typed domain identity interface for `authority_scope` at `src/relationships/representation/authority_scope.rs`. Exact master `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 4215; verified pinned master bytes f92f21c4bca020860b7ecc05f7cb6133a3fa2a87. RepresentationScopeDescription {representation_ref, claim_scope_ref, authority_document_ref?, owner_observation_state}

# Does not own

No actual identity data, credential, financial or legal determination, permission decision, evidence payload, personal attribute, data disclosure, active configuration, real operation or mutation is owned. Domain identity owns economic record meaning and descriptive status; authoritative components own their decisions and effects (including Compliance, Security, Ownership, Documents, Accounting, Events and Database as applicable).

# Invariants

- A described scope is not an authoritative grant, legal validity or permission to act. No actual representation procedure.
- The typed descriptor retains scope, kind, edition and attributed status; missing result cannot be inferred.
- Documentary qualification is distinct from runtime implementation and actual verification.

# Integration

```text
synthetic scoped owner-attributed reference descriptions
    ↓
authority_scope typed domain-interface boundary
    ↓
documentary evidence and design verification consumer
```

This interface represents descriptive domain semantics, not actual operations.

# Scalability

No semantic limit is imposed on the number of `authority_scope` scope-qualified reference and observation descriptions. Runtime and Database own physical budgets, resources and execution.

# Determinism

Equal synthetic descriptors, kinds, editions, scopes and attributed outcome labels retain identical meaning. Absent, Unknown, NotRun and reported states remain explicit; distinct scope or edition never merges by display text.

# Resource safety

Only fictional inert labels and descriptions are used, never real people, business or identity records, credentials, contact details, evidence contents, network endpoints, protected resources, actual operations or external communication.

# Errors

A missing required reference, absent owner attribution, edition/scope incompatibility or unreported result yields an unresolved descriptive state. A negative outcome remains attributed to its owner, not an independent new identity determination or authorization.

# Serialization

Illustrative typed metadata fields are precisely those named in Ownership. Preserve kind, edition, scope and attributed status; encode Unknown distinct from absent and negative reported outcome. No wire, persistence, actual evidence or credential formats are defined here.

# Testing

Proposed synthetic case `ID142-8124` — NotRun: Mock R1 named scope K1, K2 unknown. Scope label does not authorize K1 or K2. This case covers typed reference/evidence semantics without actual identity processing, approval, access, financial or runtime behavior.
