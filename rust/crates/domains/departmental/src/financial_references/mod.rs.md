<!-- Src Financial References module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named financial references module interfaces, including `accounting_fact_reference.rs`, `asset_reference.rs`, `commitment_reference.rs`, `currency_context.rs`, `financial_snapshot_reference.rs`, `journal_reference.rs`, `ledger_commitment_receipt.rs`, `liability_reference.rs`, `recognised_expense_reference.rs`, `recognised_revenue_reference.rs`, `valuation_reference.rs`, `verification.rs`. The pinned owner design declares `src/financial_references/mod.rs` at line 1943.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Compose and expose the designated family contracts without reinterpreting owner outcomes. Immediate siblings in scope: `accounting_fact_reference`, `asset_reference`, `commitment_reference`, `currency_context`, `financial_snapshot_reference`, `journal_reference`, `ledger_commitment_receipt`, `liability_reference`, `recognised_expense_reference`, `recognised_revenue_reference`, `valuation_reference`, `verification`. Require callers to use the individual contract for state transitions; module initialization produces no domain effect. Scope every state or reference to the authoritative organization and, where applicable, Book and tenant. Disallow mutations unless the exact expected revision, applicable authority and prerequisite evidence match. Expose each previously verified child interface only in its declared role: `accounting_fact_reference.rs`, `asset_reference.rs`, `commitment_reference.rs`, `currency_context.rs`, `financial_snapshot_reference.rs`, `journal_reference.rs`, `ledger_commitment_receipt.rs`, `liability_reference.rs`, `recognised_expense_reference.rs`, `recognised_revenue_reference.rs`, `valuation_reference.rs`, `verification.rs`. Importing the group dispatches no work.

# Integration

~~~text
Financial, asset and ledger authorities
   ↓
Src Financial References module boundary
   ↓
Departmental factual views
~~~

# Scalability

No semantic limit is imposed on valid financial references records. Read by scoped index and pinned snapshot; apply execution budgets and return explicit continuation or unavailable coverage rather than partial silent success.

# Determinism

Pin the declared input editions, effective instant and cutoff. Order by Book, currency, applicable period, financial source identity. Compare canonical values, not display labels or wall-clock arrival. Keep effective history when later corrections arrive.

# Resource safety

Use safe Rust. Scope buffers to bounded pages and avoid write locks across owner calls. Use checked exact arithmetic where quantities apply, and release uncommitted resources on cancellation; reconcile dispatched effects before retrying.

# Errors

Separate InvalidInput, ScopeDenied, StaleRevision, Conflict, EvidenceMissing and OutcomeUnknown. Report definitive rejection separately from unresolved downstream state; never coerce ambiguity to completion or zero. Rejected transitions leave prior committed state unchanged.

# Serialization

Versioned boundary fields: `source_ref`, `book_ref`, `as_of`, `amount_currency`, `commitment_ref`. Keep stable scoped identifiers, explicit units and exact values without binary float conversion. For external dates retain governing zone/calendar where applicable. Unrecognized required evidence or enum revisions must not activate state.

# Testing

**Proposed; NotRun.** Charging, costing and finance (NotRun). At approved USD2.50 per accepted unit for C, the supported draft amount is USD15.00; no receipt means not posted. Legacy approved bill with a proposed entry remains a legacy response, not Ledger confirmation. For a USD90.00 pool, certified headcounts 2:1 yield Costing USD60.00/USD30.00; an equal-share USD45/USD45 legacy response stays compatible but does not qualify as headcount allocation. A per-line Costing record without final pool outcome remains incomplete. In a synthetic composition fixture, import each previously qualified child (`accounting_fact_reference.rs`, `asset_reference.rs`, `commitment_reference.rs`, `currency_context.rs`, `financial_snapshot_reference.rs`, `journal_reference.rs`, `ledger_commitment_receipt.rs`, `liability_reference.rs`, `recognised_expense_reference.rs`, `recognised_revenue_reference.rs`, `valuation_reference.rs`, `verification.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
