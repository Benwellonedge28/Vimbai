# Ownership

This file owns the design of boundary description for a Tenancy-owned organisation reference, at the planned path `src/integration/tenancy/organisation_reference.rs`. This is a documentary, non-operational contract for descriptive reference metadata only. Its architecture anchor is `rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md` line 2042 (tree entry `organisation_reference.rs`).

# Does not own

This file does not own authentication, credential operations, access decisions, permission issuance, recovery execution, surveillance, live records, or protected information. The owning component remains authoritative; this companion does not create a parallel implementation or general identifier framework.

# Invariants

- An organisation reference identifies a Tenancy-owned entity in documentation; not membership, invitation, authentication or permitted use.
- Documentation must not transform a label or reference into proof of authority.
- Proposed design status is distinct from implementation or test execution.

# Integration

```text
Tenancy reference descriptor
    ↓
organisation reference boundary
    ↓
identity integration designers
```

This describes documentary relationships, not a runtime control flow. The existing owning component's compatible definitions take precedence.

# Scalability

No semantic limit is imposed on organisation reference documentation entries. A documentary reference catalog is not a registry of live identities.

# Determinism

Identical synthetic metadata and declared reference kinds describe the same documentary item. Edition, kind, or owner differences must not disappear through display formatting.

# Resource safety

No membership lists, invitations, or access data. Examples are invented and carry no credentials or private records; this companion neither queries nor mutates an authoritative store.

# Errors

Organisation reference has missing owner kind is a documentary qualification failure. Report it as unresolved metadata, not a grant or denial, and do not infer a missing owner or state.

# Serialization

The proposed documentary representation is limited to: Tenancy owner kind, organisation reference kind, opaque synthetic label. It is illustrative only and does not define a wire interface or actual storage format.

# Testing

Proposed synthetic case `PI-DOC-ORGANISATION-REFERENCE-2042` — NotRun: Synthetic organisation O-1 and book O-1 differ by owner and record kind; neither implies a membership. This case checks documentation distinctions only; no authentication, access, recovery or production behavior is tested.
