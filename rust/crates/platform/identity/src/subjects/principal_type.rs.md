# Ownership

This file owns the design of classification labels for documented operational principal categories, at the planned path `src/subjects/principal_type.rs`. This is a documentary, non-operational contract for descriptive reference metadata only. Its architecture anchor is `rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md` line 400 (tree entry `principal_type.rs`).

# Does not own

This file does not own authentication, credential operations, access decisions, permission issuance, recovery execution, surveillance, live records, or protected information. The owning component remains authoritative; this companion does not create a parallel implementation or general identifier framework.

# Invariants

- Human, device, service, workload and automation are descriptive categories; none imply a role or an economic participant.
- Documentation must not transform a label or reference into proof of authority.
- Proposed design status is distinct from implementation or test execution.

# Integration

```text
master principal categories
    ↓
principal-kind definition
    ↓
subject design catalog
```

This describes documentary relationships, not a runtime control flow. The existing owning component's compatible definitions take precedence.

# Scalability

No semantic limit is imposed on future principal categories. A documentary reference catalog is not a registry of live identities.

# Determinism

Identical synthetic metadata and declared reference kinds describe the same documentary item. Edition, kind, or owner differences must not disappear through display formatting.

# Resource safety

No live principal registration, identity proof, or permission records. Examples are invented and carry no credentials or private records; this companion neither queries nor mutates an authoritative store.

# Errors

Unrecognized category remains unknown is a documentary qualification failure. Report it as unresolved metadata, not a grant or denial, and do not infer a missing owner or state.

# Serialization

The proposed documentary representation is limited to: Versioned principal category label; retain unknown category without attribution. It is illustrative only and does not define a wire interface or actual storage format.

# Testing

Proposed synthetic case `PI-DOC-PRINCIPAL-TYPE-400` — NotRun: A fictional service-category label cannot be relabeled as human simply because both examples use the string Example. This case checks documentation distinctions only; no authentication, access, recovery or production behavior is tested.
