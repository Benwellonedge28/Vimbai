# Ownership

This file owns the design of boundary description for an opaque Domain Identity economic subject reference, at the planned path `src/integration/domain_identity/economic_subject_reference.rs`. This is a documentary, non-operational contract for descriptive reference metadata only. Its architecture anchor is `rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md` line 2020 (tree entry `economic_subject_reference.rs`).

# Does not own

This file does not own authentication, credential operations, access decisions, permission issuance, recovery execution, surveillance, live records, or protected information. The owning component remains authoritative; this companion does not create a parallel implementation or general identifier framework.

# Invariants

- The economic subject reference belongs to Domain Identity and is not the operational principal ID; association does not follow from equality of labels.
- Documentation must not transform a label or reference into proof of authority.
- Proposed design status is distinct from implementation or test execution.

# Integration

```text
Domain Identity reference descriptor
    ↓
economic subject reference boundary
    ↓
Platform Identity integration designers
```

This describes documentary relationships, not a runtime control flow. The existing owning component's compatible definitions take precedence.

# Scalability

No semantic limit is imposed on opaque economic subject reference design entries. A documentary reference catalog is not a registry of live identities.

# Determinism

Identical synthetic metadata and declared reference kinds describe the same documentary item. Edition, kind, or owner differences must not disappear through display formatting.

# Resource safety

Neither private identity records nor an association mechanism are in scope. Examples are invented and carry no credentials or private records; this companion neither queries nor mutates an authoritative store.

# Errors

Unattributed economic reference is a documentary qualification failure. Report it as unresolved metadata, not a grant or denial, and do not infer a missing owner or state.

# Serialization

The proposed documentary representation is limited to: Owner kind, record kind and synthetic opaque reference. It is illustrative only and does not define a wire interface or actual storage format.

# Testing

Proposed synthetic case `PI-DOC-ECONOMIC-SUBJECT-REFERENCE-2020` — NotRun: Fictional economic subject E-1 and operational principal E-1 have equal characters but different reference kinds. This case checks documentation distinctions only; no authentication, access, recovery or production behavior is tested.
