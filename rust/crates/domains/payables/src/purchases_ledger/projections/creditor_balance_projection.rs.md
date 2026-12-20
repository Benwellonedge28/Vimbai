<!-- Payables creditor balance projection contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the creditor balance projection contract for Payables `purchases_ledger/projections`. The planned target `src/purchases_ledger/projections/creditor_balance_projection.rs` appears in the pinned master at source line 598.

# Does not own

This file does not own supplier funds, payment execution, custody, Banking observations, Accounting recognition, authoritative ledger posting, budget reservations or access grants; no communication, payment execution, credit decision, or financial effect.

# Invariants

Keep creditor and obligation identity separate from names, payee instructions and source documents. Preserve original signed movement history; use qualified source evidence for open amounts and never infer a payable from dispatch or a purchase order alone. Publish creditor balance projection with currency, basis and availability evidence. An unapplied receipt, expected payment or internally booked value is not an applied reduction.

# Integration

~~~text
qualified supplier, obligation and original document evidence
   ↓
Payables creditor balance projection contract
   ↓
scoped open payables and controls
~~~

# Scalability

No semantic limit is imposed on eligible creditor balance projection work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SourceUnqualified`, `ObligationDuplicate`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CreditorId`, `ObligationId`, `SourceDocumentRef`, `BookScope`, `SourceRevision`, `Currency`, `Amount`, `DueBasis`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A USD 100 accepted supplier bill is one open item. A repeat invoice import does not double it; a same-number bill from another qualified creditor remains distinct. Verify the creditor balance projection result tracks its own scoped evidence; an unavailable owner result stays unresolved.
