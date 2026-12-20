<!-- Customers / discount eligibility; planned design only, no implementation claimed. -->

# Ownership

This file owns the discount eligibility contract for Invoicing `customers/commercial_terms`. The planned target `src/customers/commercial_terms/discount_eligibility.rs` appears in the [pinned master](../../../INVOICING-DESIGN.md) at source line 475.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants. No protected action is initiated by this companion.

# Invariants

Keep draft, quote, proforma, issued invoice and business acceptance separate. Bind numbering to authorized scope and original issuance key. Frozen issued lines, amount/currency and IDs never silently change; amendments are append-only. Carry discount eligibility with the exact named customers / commercial terms record, original scope and owner status. Do not infer commitment, authority or verified cash from a label. A candidate invoice, qualified issuance, verified application and a durable posting receipt are separate evidence states. No settlement or external dispatch here.

# Integration

~~~text
qualified customer, exact source lines and authorized issuance
   ↓
Customers / discount eligibility
   ↓
immutable issued invoice and document views
~~~

# Scalability

No semantic limit is imposed on eligible discount eligibility work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IssuanceDenied`, `NumberConflict`, `LineEvidenceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InvoiceId`, `CustomerId`, `BookScope`, `Edition`, `NumberingSeries`, `LineId`, `Amount`, `Currency`, `AuthorityRef`, `IssuedAt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise a qualifying fixture and one counterexample at this boundary: Carry discount eligibility with the exact named customers / commercial terms record, original scope and owner status. The latter must retain prior qualified state and cannot grant authority. Replace only the quoted or rule edition and keep the reported amount equal; the new approval cannot be inherited and past issued amounts remain unchanged.
