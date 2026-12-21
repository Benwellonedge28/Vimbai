# Ownership

This file owns the design of opaque principal identifier kind, at the planned path `src/foundation/principal_id.rs`. This is a documentary, non-operational contract for descriptive reference metadata only. Its architecture anchor is `rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md` line 344 (tree entry `principal_id.rs`).

# Does not own

This file does not own authentication, credential operations, access decisions, permission issuance, recovery execution, surveillance, live records, or protected information. The owning component remains authoritative; this companion does not create a parallel implementation or general identifier framework.

# Invariants

- The identifier represents an operational principal, which can be human or nonhuman; it never describes a legal person or grants access.
- Documentation must not transform a label or reference into proof of authority.
- Proposed design status is distinct from implementation or test execution.

# Integration

```text
principal-labeled reference
    ↓
principal ID type reference
    ↓
subject documentation consumers
```

This describes documentary relationships, not a runtime control flow. The existing owning component's compatible definitions take precedence.

# Scalability

No semantic limit is imposed on principal labels. A documentary reference catalog is not a registry of live identities.

# Determinism

Identical synthetic metadata and declared reference kinds describe the same documentary item. Edition, kind, or owner differences must not disappear through display formatting.

# Resource safety

Only opaque synthetic references, no personal profiles. Examples are invented and carry no credentials or private records; this companion neither queries nor mutates an authoritative store.

# Errors

Wrong identifier kind is a documentary qualification failure. Report it as unresolved metadata, not a grant or denial, and do not infer a missing owner or state.

# Serialization

The proposed documentary representation is limited to: Principal identifier kind plus opaque label. It is illustrative only and does not define a wire interface or actual storage format.

# Testing

Proposed synthetic case `PI-DOC-PRINCIPAL-ID-344` — NotRun: The same mock label p-01 in the account-ID and principal-ID kinds cannot merge those descriptions. This case checks documentation distinctions only; no authentication, access, recovery or production behavior is tested.
