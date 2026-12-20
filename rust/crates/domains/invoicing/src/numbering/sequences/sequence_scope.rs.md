<!-- Sequence Scope scoped contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the sequence scope contract for Invoicing `numbering/sequences`. The pinned owner design declares `src/numbering/sequences/sequence_scope.rs` at line 686.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants.

# Invariants

Keep draft, quote, proforma, issued invoice and business acceptance separate. Bind numbering to authorized scope and original issuance key. Frozen issued lines, amount/currency and IDs never silently change; amendments are append-only. Pin sequence scope with exact qualified scope, timestamp basis and source edition; a fresh record is never a replacement for independently retained history.

# Integration

~~~text
qualified customer, exact source lines and authorized issuance
   ↓
Sequence Scope scoped contract
   ↓
immutable issued invoice and document views
~~~

# Scalability

No semantic limit is imposed on eligible sequence scope work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IssuanceDenied`, `NumberConflict`, `LineEvidenceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InvoiceId`, `CustomerId`, `BookScope`, `Edition`, `NumberingSeries`, `LineId`, `Amount`, `Currency`, `AuthorityRef`, `IssuedAt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A quote for USD 100 is only a quote. Approved issuance creates one numbered invoice identified and frozen by scope; retry yields original issued result, not a second number. File-specific observation to verify: Pin sequence scope with exact qualified scope, timestamp basis and source edition; a fresh record is never a replacement for independently retained history. Watch the retained prior cut and prove no newly qualified owner outcome from missing evidence.
