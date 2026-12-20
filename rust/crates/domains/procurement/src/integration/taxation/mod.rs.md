<!-- Src Integration Taxation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `tax_context.rs`, `tax_result_reference.rs`. The pinned owner design declares `src/integration/taxation/mod.rs` at line 2055.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Procurement owns prepared sourcing/award evidence; Purchases owns authorized orders, Inventory stock, Budgeting reservations, Payables obligations, Accounting recognition, Ledger Services posting. A workflow result or message cannot substitute for authoritative outcomes. Expose the mapped child interfaces: `tax_context.rs`, `tax_result_reference.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods. Verify the declared composition of these previously qualified child contracts: `tax_context.rs`, `tax_result_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
versioned original owner facts and qualified approved sourcing outcomes
   ↓
Src Integration Taxation interface composition
   ↓
separate domain receipts and qualified handoffs
~~~

# Scalability

No semantic limit is imposed on eligible integration / taxation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OwnerEvidenceMissing`, `UnqualifiedAuthority`, `ReceiptMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OwnerRef`, `Scope`, `SourceRevision`, `ApprovalRef`, `ReceiptKind`, `OperationId`, `Amount`, `Currency`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An approved award and scoped reservation are present but stock receipt absent. Do not treat inventory or a payable as recognized. Verify each downstream stage from its original owner. For this module, compare closure over `tax_context.rs`, `tax_result_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
