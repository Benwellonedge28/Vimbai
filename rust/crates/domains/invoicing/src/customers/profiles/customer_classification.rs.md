<!-- Invoicing customer classification contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the customer classification contract for Invoicing `customers/profiles`. The planned target `src/customers/profiles/customer_classification.rs` appears in the pinned master at source line 466.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants; no communication, payment execution, credit decision, or financial effect.

# Invariants

Keep draft, quote, proforma, issued invoice and business acceptance separate. Bind numbering to authorized scope and original issuance key. Frozen issued lines, amount/currency and IDs never silently change; amendments are append-only. Carry customer classification with the exact named customers / profiles record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

# Integration

~~~text
qualified customer, exact source lines and authorized issuance
   ↓
Invoicing customer classification contract
   ↓
immutable issued invoice and document views
~~~

# Scalability

No semantic limit is imposed on eligible customer classification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IssuanceDenied`, `NumberConflict`, `LineEvidenceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InvoiceId`, `CustomerId`, `BookScope`, `Edition`, `NumberingSeries`, `LineId`, `Amount`, `Currency`, `AuthorityRef`, `IssuedAt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A quote for USD 100 is only a quote. Approved issuance creates one numbered invoice identified and frozen by scope; retry yields original issued result, not a second number. Verify the customer classification result tracks its own scoped evidence; an unavailable owner result stays unresolved.
