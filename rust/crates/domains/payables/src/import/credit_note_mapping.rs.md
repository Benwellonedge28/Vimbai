<!-- Payables credit note mapping contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the credit note mapping contract for Payables `import`. The planned target `src/import/credit_note_mapping.rs` appears in the pinned master at source line 2685.

# Does not own

This file does not own supplier funds, payment execution, custody, Banking observations, Accounting recognition, authoritative ledger posting, budget reservations or access grants; no external publication or dispatch, physical control, credit decision, or financial effect.

# Invariants

Original document and exact line provenance survive capture. Match order, invoice and independently accepted quantities, not supplier name or first candidate. A missing source or unreadable OCR field remains unqualified. Map credit note mapping by explicit qualified edition and preserve original evidence; unknown context prevents cutover rather than selecting a default.

# Integration

~~~text
versioned invoices, purchase order and accepted receipt evidence
   ↓
Payables credit note mapping contract
   ↓
qualified match and discrepancy review
~~~

# Scalability

No semantic limit is imposed on eligible credit note mapping work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SourceMissing`, `MatchAmbiguous`, `UnsupportedQuantity`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DocumentId`, `SupplierId`, `OrderRef`, `ReceiptRef`, `LineId`, `Amount`, `Currency`, `TaxBasis`, `MatchStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Ten units are ordered at USD 2, but only seven accepted; USD 14 supported and USD 6 disputed. Never pass the full USD 20 on dispatch evidence alone. Verify the credit note mapping result tracks its own scoped evidence; an unavailable owner result stays unresolved.
