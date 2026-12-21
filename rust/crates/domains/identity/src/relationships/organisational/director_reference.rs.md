# Ownership

This file owns the abstract typed domain identity interface for `director_reference` at `src/relationships/organisational/director_reference.rs`. Exact master `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 1026; verified pinned master bytes f92f21c4bca020860b7ecc05f7cb6133a3fa2a87. OrganisationDirectorRoleRef {organisation_ref, relationship_kind_ref, relationship_edition, opaque_role_record_ref}

# Does not own

No actual identity data, credential, financial or legal determination, permission decision, evidence payload, personal attribute, data disclosure, active configuration, real operation or mutation is owned. Domain identity owns economic record meaning and descriptive status; authoritative components own their decisions and effects (including Compliance, Security, Ownership, Documents, Accounting, Events and Database as applicable).

# Invariants

- Organisational role relation is distinct from governance authority, financial ownership or personal identity.
- The typed descriptor retains scope, kind, edition and attributed status; missing result cannot be inferred.
- Documentary qualification is distinct from runtime implementation and actual verification.

# Integration

```text
synthetic scoped owner-attributed reference descriptions
    ↓
director_reference typed domain-interface boundary
    ↓
documentary evidence and design verification consumer
```

This interface represents descriptive domain semantics, not actual operations.

# Scalability

No semantic limit is imposed on the number of `director_reference` scope-qualified reference and observation descriptions. Runtime and Database own physical budgets, resources and execution.

# Determinism

Equal synthetic descriptors, kinds, editions, scopes and attributed outcome labels retain identical meaning. Absent, Unknown, NotRun and reported states remain explicit; distinct scope or edition never merges by display text.

# Resource safety

Only fictional inert labels and descriptions are used, never real people, business or identity records, credentials, contact details, evidence contents, network endpoints, protected resources, actual operations or external communication.

# Errors

A missing required reference, absent owner attribution, edition/scope incompatibility or unreported result yields an unresolved descriptive state. A negative outcome remains attributed to its owner, not an independent new identity determination or authorization.

# Serialization

Illustrative typed metadata fields are precisely those named in Ownership. Preserve kind, edition, scope and attributed status; encode Unknown distinct from absent and negative reported outcome. No wire, persistence, actual evidence or credential formats are defined here.

# Testing

Proposed synthetic case `ID142-8107` — NotRun: Mock organisation O1 and O2 both refer role D1; relationship scope differs. This case covers typed reference/evidence semantics without actual identity processing, approval, access, financial or runtime behavior.
