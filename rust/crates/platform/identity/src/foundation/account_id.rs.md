# Ownership

This file owns the design of opaque account identifier kind, at the planned path `src/foundation/account_id.rs`. This is a documentary, non-operational contract for descriptive reference metadata only. Its architecture anchor is `rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md` line 345 (tree entry `account_id.rs`).

# Does not own

This file does not own authentication, credential operations, access decisions, permission issuance, recovery execution, surveillance, live records, or protected information. The owning component remains authoritative; this companion does not create a parallel implementation or general identifier framework.

# Invariants

- An account ID is a typed label distinct from an economic subject ID; it is not the account record or proof of identity.
- Documentation must not transform a label or reference into proof of authority.
- Proposed design status is distinct from implementation or test execution.

# Integration

```text
account-labeled reference
    ↓
account ID type reference
    ↓
account design consumers
```

This describes documentary relationships, not a runtime control flow. The existing owning component's compatible definitions take precedence.

# Scalability

No semantic limit is imposed on account labels. A documentary reference catalog is not a registry of live identities.

# Determinism

Identical synthetic metadata and declared reference kinds describe the same documentary item. Edition, kind, or owner differences must not disappear through display formatting.

# Resource safety

Identity-owned identifier-kind labels; no name or address. Examples are invented and carry no credentials or private records; this companion neither queries nor mutates an authoritative store.

# Errors

Wrong-kind label is a documentary qualification failure. Report it as unresolved metadata, not a grant or denial, and do not infer a missing owner or state.

# Serialization

The proposed documentary representation is limited to: Identifier kind plus opaque synthetic reference. It is illustrative only and does not define a wire interface or actual storage format.

# Testing

Proposed synthetic case `PI-DOC-ACCOUNT-ID-345` — NotRun: Opaque synthetic labels a-01 and a-02 remain distinct; a-01 and principal label a-01 remain different types. This case checks documentation distinctions only; no authentication, access, recovery or production behavior is tested.
