# Ownership

This file owns read-side administrative comparison of supplied charge-document amounts and independent receipt/waiver references. Exact planned Rust target `rust/crates/domains/transport/src/tolls/toll_reconciliation.rs` is identified by the [owning design](../../TRANSPORT-DESIGN.md) at line 1959 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L1959)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own charging or settling tolls, identifying movement or actual locations, changing financial records. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Do not net charges using a proposed waiver or unmatched receipt; report known exact currency amounts and missing independent evidence separately.

# Integration

```text
supplied historical administrative charge and receipt refs
   ↓
toll document reconciliation reader
   ↓
financial evidence reviewer
```

# Scalability

No semantic limit is imposed on charge, receipt and reference editions. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `Book, ChargeRef, EvidenceRef, SourceEdition`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `ReceiptMismatch`, `CurrencyConflict`, `CoverageIncomplete`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `ChargeRef`, `ReportedCharge`, `Currency`, `ReceiptRef`, `ExemptionRef`, `CoverageStatus` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** An ordinary synthetic charge note EUR3 has independent EUR2 receipt against a different charge ID and pending exemption note. Reader reports EUR3 and settlement unresolved; no netting or financial effect. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [T125-G](../../TRANSPORT-FLEET-AND-READINESS-ACCEPTANCE-125.md#t125-g); the reference explains the owner boundary but does not certify implementation.
