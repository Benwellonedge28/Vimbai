<!-- Invoice intake / structured import binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the structured import binding contract for Payables `invoice_intake/channels`. The planned target `src/invoice_intake/channels/structured_import_binding.rs` appears in the [pinned master](../../../PAYABLES-DESIGN.md) at source line 707.

# Does not own

This file does not own supplier funds, payment execution, custody, Banking observations, Accounting recognition, authoritative ledger posting, budget reservations or access grants. No protected action is initiated by this companion.

# Invariants

Original document and exact line provenance survive capture. Match order, invoice and independently accepted quantities, not supplier name or first candidate. A missing source or unreadable OCR field remains unqualified. Map structured import binding by explicit qualified edition and preserve original evidence; unknown context prevents cutover rather than selecting a default. Keep submitted, matched, approved and applied evidence distinct; a matching or approval status alone neither moves funds nor posts a ledger effect.

# Integration

~~~text
versioned invoices, purchase order and accepted receipt evidence
   ↓
Invoice intake / structured import binding
   ↓
qualified match and discrepancy review
~~~

# Scalability

No semantic limit is imposed on eligible structured import binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SourceMissing`, `MatchAmbiguous`, `UnsupportedQuantity`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DocumentId`, `SupplierId`, `OrderRef`, `ReceiptRef`, `LineId`, `Amount`, `Currency`, `TaxBasis`, `MatchStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise a qualifying fixture and one counterexample at this boundary: Map structured import binding by explicit qualified edition and preserve original evidence; unknown context prevents cutover rather than selecting a default. The latter must retain prior qualified state and cannot grant authority. Use the same amount with a different Book, source edition or scoped counterparty as the adjacent rejection case.
