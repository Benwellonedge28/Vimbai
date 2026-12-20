<!-- Src Matching Evidence module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named evidence module interfaces, including `contract_binding.rs`, `goods_receipt_binding.rs`, `inspection_binding.rs`, `invoice_binding.rs`, `purchase_order_binding.rs`, `service_acceptance_binding.rs`. The pinned owner design declares `src/matching/evidence/mod.rs` at line 759.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Original document and exact line provenance survive capture. Match order, invoice and independently accepted quantities, not supplier name or first candidate. A missing source or unreadable OCR field remains unqualified. Expose declared child interfaces: `contract_binding.rs`, `goods_receipt_binding.rs`, `inspection_binding.rs`, `invoice_binding.rs`, `purchase_order_binding.rs`, `service_acceptance_binding.rs`. Import is inert and cannot approve or move money. Expose each previously verified child interface only in its declared role: `contract_binding.rs`, `goods_receipt_binding.rs`, `inspection_binding.rs`, `invoice_binding.rs`, `purchase_order_binding.rs`, `service_acceptance_binding.rs`. Importing the group dispatches no work.

# Integration

~~~text
versioned invoices, purchase order and accepted receipt evidence
   ↓
Src Matching Evidence module boundary
   ↓
qualified match and discrepancy review
~~~

# Scalability

No semantic limit is imposed on eligible matching / evidence module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SourceMissing`, `MatchAmbiguous`, `UnsupportedQuantity`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DocumentId`, `SupplierId`, `OrderRef`, `ReceiptRef`, `LineId`, `Amount`, `Currency`, `TaxBasis`, `MatchStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Ten units are ordered at USD 2, but only seven accepted; USD 14 supported and USD 6 disputed. Never pass the full USD 20 on dispatch evidence alone. In a synthetic composition fixture, import each previously qualified child (`contract_binding.rs`, `goods_receipt_binding.rs`, `inspection_binding.rs`, `invoice_binding.rs`, `purchase_order_binding.rs`, `service_acceptance_binding.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
