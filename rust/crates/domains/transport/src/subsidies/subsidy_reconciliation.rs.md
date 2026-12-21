# Ownership

This file owns an administrative comparison of supplied aggregate subsidy worksheet, service-count evidence and independent reported settlement references. Exact planned Rust target `rust/crates/domains/transport/src/subsidies/subsidy_reconciliation.rs` is identified by the [owning design](../../TRANSPORT-DESIGN.md) at line 1886 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L1886)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own submitting claims, settling funds, individual eligibility decisions, recognition or Ledger posting. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Amounts retain exact currency and source identities; an acknowledgement is not settlement and no aggregate evidence can repair missing independent receipts.

# Integration

```text
externally supplied anonymized worksheet and receipt refs
   ↓
subsidy evidence reconciliation reader
   ↓
administrative financial evidence reviewer
```

# Scalability

No semantic limit is imposed on worksheet and independent receipt reference editions. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `Book, WorksheetRef, ReceiptRef, Edition`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `CurrencyMismatch`, `ReceiptUnknown`, `ReferenceConflict`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `WorksheetRef`, `AgreementRef`, `ProposedAmount`, `Currency`, `ReceiptRef`, `SettlementEvidenceStatus` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Synthetic subsidy worksheet records USD20 proposed with acknowledgement reference but no settlement receipt. Reader reports USD20 proposed and settlement unknown, without recognized amount or claim. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [T123-I](../../TRANSPORT-PLANNING-AND-DISPATCH-ACCEPTANCE-123.md#t123-i); the reference explains the owner boundary but does not certify implementation.
