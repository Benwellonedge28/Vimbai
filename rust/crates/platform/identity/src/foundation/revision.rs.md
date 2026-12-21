# Ownership

This file owns the design of revision metadata scoped to a documented identity record, at the planned path `src/foundation/revision.rs`. This is a documentary, non-operational contract for descriptive reference metadata only. Its architecture anchor is `rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md` line 356 (tree entry `revision.rs`).

# Does not own

This file does not own authentication, credential operations, access decisions, permission issuance, recovery execution, surveillance, live records, or protected information. The owning component remains authoritative; this companion does not create a parallel implementation or general identifier framework.

# Invariants

- A revision is tied to one record reference; an unrelated record with the same revision number is not equivalent.
- Documentation must not transform a label or reference into proof of authority.
- Proposed design status is distinct from implementation or test execution.

# Integration

```text
documented record revision
    ↓
revision reference
    ↓
compatibility documentation
```

This describes documentary relationships, not a runtime control flow. The existing owning component's compatible definitions take precedence.

# Scalability

No semantic limit is imposed on revision history entries. A documentary reference catalog is not a registry of live identities.

# Determinism

Identical synthetic metadata and declared reference kinds describe the same documentary item. Edition, kind, or owner differences must not disappear through display formatting.

# Resource safety

No account state access or history contents. Examples are invented and carry no credentials or private records; this companion neither queries nor mutates an authoritative store.

# Errors

Record scope missing is a documentary qualification failure. Report it as unresolved metadata, not a grant or denial, and do not infer a missing owner or state.

# Serialization

The proposed documentary representation is limited to: Opaque record reference, revision label, document schema version. It is illustrative only and does not define a wire interface or actual storage format.

# Testing

Proposed synthetic case `PI-DOC-REVISION-356` — NotRun: Synthetic account A revision 2 and account B revision 2 are distinct metadata; revision 2 is not a timestamp. This case checks documentation distinctions only; no authentication, access, recovery or production behavior is tested.
