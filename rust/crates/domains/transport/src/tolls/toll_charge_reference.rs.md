# Ownership

This file owns exact currency amount and documentary charge-reference metadata supplied by an independent owner. Exact planned Rust target `rust/crates/domains/transport/src/tolls/toll_charge_reference.rs` is identified by the [owning design](../../TRANSPORT-DESIGN.md) at line 1956 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L1956)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own computing tariffs, collecting charges, waiving charges or settlement. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Reported charge amount and independent settlement reference are distinct; missing currency is unresolved and charge document must match its source identity.

# Integration

```text
supplied historical administrative charge note
   ↓
charge-reference reader
   ↓
documentary reconciliation summary
```

# Scalability

No semantic limit is imposed on charge records and editions. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `Book, ChargeRef, Edition`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `CurrencyMissing`, `ReferenceConflict`, `SettlementUnknown`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `ChargeRef`, `Amount`, `Currency`, `EvidenceStatus`, `SourceEdition` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Synthetic charge note records USD2, no receipt. Reader reports USD2 charged as externally supplied and payment unknown; cannot collect or waive. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [T125-G](../../TRANSPORT-FLEET-AND-READINESS-ACCEPTANCE-125.md#t125-g); the reference explains the owner boundary but does not certify implementation.
