# Ownership

This file owns opaque historical toll-record reference associated with administrative charge documents. Exact planned Rust target `rust/crates/domains/transport/src/tolls/toll_location_reference.rs` is identified by the [owning design](../../TRANSPORT-DESIGN.md) at line 1954 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L1954)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own mapping, navigation, route planning, real vehicle tracking or toll charging. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

An opaque location document-reference remains scoped to its originating historical paperwork; absent or changed reference is explicit and supplies no coordinates or live route information.

# Integration

```text
independently supplied historical charge paperwork
   ↓
toll document location-reference reader
   ↓
administrative charge reconciliation
```

# Scalability

No semantic limit is imposed on opaque document reference editions. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `Book, ChargeDocumentRef, PlaceDocumentRef, Edition`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `MissingPlaceReference`, `ScopeMismatch`, `EditionConflict`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `ChargeDocumentRef`, `PlaceDocumentRef`, `SourceEdition`, `CoverageStatus` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Synthetic charge documents A and B use alias PLACE but different reference revisions. Reader keeps them distinct, reveals no coordinates or actual travel. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [T125-G](../../TRANSPORT-FLEET-AND-READINESS-ACCEPTANCE-125.md#t125-g); the reference explains the owner boundary but does not certify implementation.
