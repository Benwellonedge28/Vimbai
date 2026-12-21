<!-- Src Invoices Validation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named validation module interfaces, including `currency_validation.rs`, `customer_validation.rs`, `date_validation.rs`, `issuance_validation.rs`, `line_validation.rs`, `numbering_validation.rs`, `tax_evidence_validation.rs`, `total_validation.rs`. The pinned owner design declares `src/invoices/validation/mod.rs` at line 546.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Keep draft, quote, proforma, issued invoice and business acceptance separate. Bind numbering to authorized scope and original issuance key. Frozen issued lines, amount/currency and IDs never silently change; amendments are append-only. Expose declared child interfaces: `currency_validation.rs`, `customer_validation.rs`, `date_validation.rs`, `issuance_validation.rs`, `line_validation.rs`, `numbering_validation.rs`, `tax_evidence_validation.rs`, `total_validation.rs`. Import is inert and cannot approve or move money. Expose each previously verified child interface only in its declared role: `currency_validation.rs`, `customer_validation.rs`, `date_validation.rs`, `issuance_validation.rs`, `line_validation.rs`, `numbering_validation.rs`, `tax_evidence_validation.rs`, `total_validation.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified customer, exact source lines and authorized issuance
   ↓
Src Invoices Validation module boundary
   ↓
immutable issued invoice and document views
~~~

# Scalability

No semantic limit is imposed on eligible invoices / validation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IssuanceDenied`, `NumberConflict`, `LineEvidenceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InvoiceId`, `CustomerId`, `BookScope`, `Edition`, `NumberingSeries`, `LineId`, `Amount`, `Currency`, `AuthorityRef`, `IssuedAt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A quote for USD 100 is only a quote. Approved issuance creates one numbered invoice identified and frozen by scope; retry yields original issued result, not a second number. In a synthetic composition fixture, import each previously qualified child (`currency_validation.rs`, `customer_validation.rs`, `date_validation.rs`, `issuance_validation.rs`, `line_validation.rs`, `numbering_validation.rs`, `tax_evidence_validation.rs`, `total_validation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
