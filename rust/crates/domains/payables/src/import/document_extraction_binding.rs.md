<!-- Payables document extraction binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the document extraction binding contract for Payables `import`. The planned target `src/import/document_extraction_binding.rs` appears in the pinned master at source line 2689.

# Does not own

This file does not own supplier funds, payment execution, custody, Banking observations, Accounting recognition, authoritative ledger posting, budget reservations or access grants; no external publication or dispatch, physical control, credit decision, or financial effect.

# Invariants

Original document and exact line provenance survive capture. Match order, invoice and independently accepted quantities, not supplier name or first candidate. A missing source or unreadable OCR field remains unqualified. Carry document extraction binding with the exact named import record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

# Integration

~~~text
versioned invoices, purchase order and accepted receipt evidence
   ↓
Payables document extraction binding contract
   ↓
qualified match and discrepancy review
~~~

# Scalability

No semantic limit is imposed on eligible document extraction binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SourceMissing`, `MatchAmbiguous`, `UnsupportedQuantity`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DocumentId`, `SupplierId`, `OrderRef`, `ReceiptRef`, `LineId`, `Amount`, `Currency`, `TaxBasis`, `MatchStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Ten units are ordered at USD 2, but only seven accepted; USD 14 supported and USD 6 disputed. Never pass the full USD 20 on dispatch evidence alone. Verify the document extraction binding result tracks its own scoped evidence; an unavailable owner result stays unresolved.
