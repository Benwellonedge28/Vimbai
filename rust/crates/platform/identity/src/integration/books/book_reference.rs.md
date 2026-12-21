# Ownership

This file owns the design of boundary description for a Books-owned Book reference, at the planned path `src/integration/books/book_reference.rs`. This is a documentary, non-operational contract for descriptive reference metadata only. Its architecture anchor is `rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md` line 2048 (tree entry `book_reference.rs`).

# Does not own

This file does not own authentication, credential operations, access decisions, permission issuance, recovery execution, surveillance, live records, or protected information. The owning component remains authoritative; this companion does not create a parallel implementation or general identifier framework.

# Invariants

- A Book reference is distinct from an account or encrypted container identifier; existence of a reference implies no rights over the Book.
- Documentation must not transform a label or reference into proof of authority.
- Proposed design status is distinct from implementation or test execution.

# Integration

```text
Books reference descriptor
    ↓
Book reference boundary
    ↓
identity integration designers
```

This describes documentary relationships, not a runtime control flow. The existing owning component's compatible definitions take precedence.

# Scalability

No semantic limit is imposed on Book reference design entries. A documentary reference catalog is not a registry of live identities.

# Determinism

Identical synthetic metadata and declared reference kinds describe the same documentary item. Edition, kind, or owner differences must not disappear through display formatting.

# Resource safety

No encrypted-file content, ownership records, keys, or access data. Examples are invented and carry no credentials or private records; this companion neither queries nor mutates an authoritative store.

# Errors

Book kind not attributable to Books is a documentary qualification failure. Report it as unresolved metadata, not a grant or denial, and do not infer a missing owner or state.

# Serialization

The proposed documentary representation is limited to: Books owner kind, Book reference kind, opaque synthetic label. It is illustrative only and does not define a wire interface or actual storage format.

# Testing

Proposed synthetic case `PI-DOC-BOOK-REFERENCE-2048` — NotRun: Synthetic Book B-1 and container B-1 use the same label but denote different types and neither establishes access. This case checks documentation distinctions only; no authentication, access, recovery or production behavior is tested.
