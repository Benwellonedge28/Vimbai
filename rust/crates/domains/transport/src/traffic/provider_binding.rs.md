# Ownership

This file owns opaque source-document provider-reference metadata for external anonymized historical public aggregates. Exact planned Rust target `rust/crates/domains/transport/src/traffic/provider_binding.rs` is identified by the [owning design](../../TRANSPORT-DESIGN.md) at line 1795 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L1795)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own connecting to a provider, subscribing to traffic feeds, validating live observation origin or accessing provider credentials. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

A provider descriptor links reported aggregate document edition to an opaque source-reference; missing provider identity or edition stays unresolved rather than trusting a default. No endpoints, credentials or contact information.

# Integration

```text
supplied anonymous historical aggregate source-document refs
   ↓
source-document descriptor reader
   ↓
historical report provenance reviewer
```

# Scalability

No semantic limit is imposed on source and report editions. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `SourceDocumentRef, ReportRef, Edition`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `MissingSourceRef`, `EditionConflict`, `ScopeMismatch`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `SourceDocumentRef`, `AnonymousAggregateReportRef`, `SourceEdition`, `CoverageStatus` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Synthetic R1 source descriptor P1 and R2 with same label but no source-reference. Reader keeps R1 documentary provenance and R2 unresolved, makes no provider calls or trust decision. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [T126-H](../../TRANSPORT-AUTHORITY-AND-RECOVERY-ACCEPTANCE-126.md#t126-h); the reference explains the owner boundary but does not certify implementation.
