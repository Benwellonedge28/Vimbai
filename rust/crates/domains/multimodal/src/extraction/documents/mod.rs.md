# Ownership

This file owns the extraction / documents module surface contract for Multimodal `extraction/documents`. The planned target `src/extraction/documents/mod.rs` appears in the [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 1220.

Exact repository placement verified against pinned master line 1220; planned design only, not implementation evidence.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Observed text, normalized candidate and accepted value are independent. Poor or conflicting evidence remains unresolved; never replace unknown currency/amount with zero. Expose only the mapped local interfaces: `asset_registers.rs`, `bank_statements.rs`, `cashbooks.rs`, `cheques.rs`, `contracts.rs`, `credit_notes.rs`, `custom.rs`, `debit_notes.rs`, `delivery_notes.rs`, `financial_statements.rs`, `inventory_registers.rs`, `invoices.rs`, `journals.rs`, `ledgers.rs`, `payslips.rs`, `purchase_orders.rs`, `receipts.rs`, `tax_documents.rs`, `trial_balances.rs`, `utility_bills.rs`. Importing starts neither processing nor financial effects.

Reconciliation rule: Expose the twenty named document-family descriptor contracts independently. Preserve each supplied source revision and provisional extraction label without issuing, posting, or modifying any document.

# Integration

```text
versioned media derivative and approved recognition outcome
   ↓
extraction / documents module surface
   ↓
human correction and structured proposal
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible extraction / documents module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AmbiguousField`, `ConfidenceUnavailable`, `IncompleteEvidence`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `span_ref`, `observed_value`, `normalized_value`, `confidence_kind`, `extractor_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A mock receipt and mock inventory-register descriptor carry the same reference text but different document-family IDs; keep their observations separate and do not infer issuance or posting.

Apply [M03](../../../MULTIMODAL-ACCEPTANCE-173.md#m03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
