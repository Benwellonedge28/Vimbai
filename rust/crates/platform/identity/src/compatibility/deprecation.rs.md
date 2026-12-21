# Ownership

This file owns the design of documentary compatibility lifecycle notice, at the planned path `src/compatibility/deprecation.rs`. This is a documentary, non-operational contract for descriptive reference metadata only. Its architecture anchor is `rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md` line 2285 (tree entry `deprecation.rs`).

# Does not own

This file does not own authentication, credential operations, access decisions, permission issuance, recovery execution, surveillance, live records, or protected information. The owning component remains authoritative; this companion does not create a parallel implementation or general identifier framework.

# Invariants

- Deprecation, retirement and replacement are distinct documentary statuses; a notice does not disable an interface or establish a replacement implementation.
- Documentation must not transform a label or reference into proof of authority.
- Proposed design status is distinct from implementation or test execution.

# Integration

```text
owner-issued design notice
    ↓
deprecation metadata reference
    ↓
release/documentation reviewers
```

This describes documentary relationships, not a runtime control flow. The existing owning component's compatible definitions take precedence.

# Scalability

No semantic limit is imposed on documentary notices. A documentary reference catalog is not a registry of live identities.

# Determinism

Identical synthetic metadata and declared reference kinds describe the same documentary item. Edition, kind, or owner differences must not disappear through display formatting.

# Resource safety

No runtime controls, call routing, or legacy credential procedures. Examples are invented and carry no credentials or private records; this companion neither queries nor mutates an authoritative store.

# Errors

Unknown lifecycle label stays unknown is a documentary qualification failure. Report it as unresolved metadata, not a grant or denial, and do not infer a missing owner or state.

# Serialization

The proposed documentary representation is limited to: Design reference, lifecycle notice label, optional replacement document reference. It is illustrative only and does not define a wire interface or actual storage format.

# Testing

Proposed synthetic case `PI-DOC-DEPRECATION-2285` — NotRun: A fictional interface marked deprecated with a replacement reference differs from one marked retired without replacement. This case checks documentation distinctions only; no authentication, access, recovery or production behavior is tested.
