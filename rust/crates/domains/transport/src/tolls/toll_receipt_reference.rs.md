# Ownership

This file owns opaque independently supplied settlement-receipt document metadata linked to charge note. Exact planned Rust target `rust/crates/domains/transport/src/tolls/toll_receipt_reference.rs` is identified by the [owning design](../../TRANSPORT-DESIGN.md) at line 1957 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L1957)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own payment processing, creating receipts, changing financial state or actual charge. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Receipt reference is linked only by exact supplied charge identity, independent receipt kind and amount currency; a provider acknowledgement alone is not a settlement receipt.

# Integration

```text
independently supplied toll receipt documents
   ↓
receipt-reference reader
   ↓
administrative reconciliation
```

# Scalability

No semantic limit is imposed on receipt reference editions. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `Book, ChargeRef, ReceiptRef, Edition`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `ReceiptKindUnknown`, `ChargeMismatch`, `CurrencyConflict`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `ChargeRef`, `ReceiptRef`, `ReportedAmount`, `Currency`, `ReceiptKind`, `EvidenceStatus` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Synthetic charge C1 USD2 has acknowledgement A, charge C2 EUR2 has receipt R. Reader leaves C1 settlement unknown and R attached only to C2. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [T125-G](../../TRANSPORT-FLEET-AND-READINESS-ACCEPTANCE-125.md#t125-g); the reference explains the owner boundary but does not certify implementation.
