<!-- Numbering / namespace allocation; planned design only, no implementation claimed. -->

# Ownership

This file owns the namespace allocation contract for Invoicing `numbering/distributed`. The planned target `src/numbering/distributed/namespace_allocation.rs` appears in the [pinned master](../../../INVOICING-DESIGN.md) at source line 692.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants. No protected action is initiated by this companion.

# Invariants

Keep draft, quote, proforma, issued invoice and business acceptance separate. Bind numbering to authorized scope and original issuance key. Frozen issued lines, amount/currency and IDs never silently change; amendments are append-only. Namespace allocation binds exact amounts, sign, currency, original account and both source IDs. Resolve through qualified evidence or expose residual and unresolved candidates. A candidate invoice, qualified issuance, verified application and a durable posting receipt are separate evidence states. No settlement or external dispatch here.

# Integration

~~~text
qualified customer, exact source lines and authorized issuance
   ↓
Numbering / namespace allocation
   ↓
immutable issued invoice and document views
~~~

# Scalability

No semantic limit is imposed on eligible namespace allocation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IssuanceDenied`, `NumberConflict`, `LineEvidenceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InvoiceId`, `CustomerId`, `BookScope`, `Edition`, `NumberingSeries`, `LineId`, `Amount`, `Currency`, `AuthorityRef`, `IssuedAt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise a qualifying fixture and one counterexample at this boundary: Namespace allocation binds exact amounts, sign, currency, original account and both source IDs. The latter must retain prior qualified state and cannot grant authority. Lose the first reply, replay under the original operation ID, then submit contrasting evidence under the same ID; re-read the original outcome and reject the conflict without a second mutation.
