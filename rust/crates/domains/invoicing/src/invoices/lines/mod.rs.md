<!-- Src Invoices Lines interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `adjustment_line.rs`, `expense_line.rs`, `goods_line.rs`, `line_item.rs`, `line_reference.rs`, `milestone_line.rs`, `quantity.rs`, `service_line.rs`, `subscription_line.rs`, `unit_of_measure_binding.rs`, `unit_price.rs`, `usage_line.rs`. The pinned owner design declares `src/invoices/lines/mod.rs` at line 519.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Keep draft, quote, proforma, issued invoice and business acceptance separate. Bind numbering to authorized scope and original issuance key. Frozen issued lines, amount/currency and IDs never silently change; amendments are append-only. Expose declared child interfaces: `adjustment_line.rs`, `expense_line.rs`, `goods_line.rs`, `line_item.rs`, `line_reference.rs`, `milestone_line.rs`, `quantity.rs`, `service_line.rs`, `subscription_line.rs`, `unit_of_measure_binding.rs`, `unit_price.rs`, `usage_line.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `adjustment_line.rs`, `expense_line.rs`, `goods_line.rs`, `line_item.rs`, `line_reference.rs`, `milestone_line.rs`, `quantity.rs`, `service_line.rs`, `subscription_line.rs`, `unit_of_measure_binding.rs`, `unit_price.rs`, `usage_line.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified customer, exact source lines and authorized issuance
   ↓
Src Invoices Lines interface composition
   ↓
immutable issued invoice and document views
~~~

# Scalability

No semantic limit is imposed on eligible invoices / lines module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IssuanceDenied`, `NumberConflict`, `LineEvidenceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InvoiceId`, `CustomerId`, `BookScope`, `Edition`, `NumberingSeries`, `LineId`, `Amount`, `Currency`, `AuthorityRef`, `IssuedAt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A quote for USD 100 is only a quote. Approved issuance creates one numbered invoice identified and frozen by scope; retry yields original issued result, not a second number. For this module, compare closure over `adjustment_line.rs`, `expense_line.rs`, `goods_line.rs`, `line_item.rs`, `line_reference.rs`, `milestone_line.rs`, `quantity.rs`, `service_line.rs`, `subscription_line.rs`, `unit_of_measure_binding.rs`, `unit_price.rs`, `usage_line.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
