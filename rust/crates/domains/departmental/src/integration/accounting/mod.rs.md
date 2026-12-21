<!-- Src Integration Accounting interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `commitment_receipt.rs`, `department_dimension.rs`, `internal_charge_requirement.rs`, `recognised_financial_facts.rs`, `reconciliation.rs`. The pinned owner design declares `src/integration/accounting/mod.rs` at line 2546.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose and expose the designated family contracts without reinterpreting owner outcomes. Immediate siblings in scope: `commitment_receipt`, `department_dimension`, `internal_charge_requirement`, `recognised_financial_facts`, `reconciliation`. Require callers to use the individual contract for state transitions; module initialization produces no domain effect. Scope every state or reference to the authoritative organization and, where applicable, Book and tenant. Disallow mutations unless the exact expected revision, applicable authority and prerequisite evidence match. Verify the declared composition of these previously qualified child contracts: `commitment_receipt.rs`, `department_dimension.rs`, `internal_charge_requirement.rs`, `recognised_financial_facts.rs`, `reconciliation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Departmental dimensions and charge requests
   ↓
Src Integration Accounting interface composition
   ↓
Accounting and Ledger Services
~~~

# Scalability

No semantic limit is imposed on valid integration/accounting records. Read by scoped index and pinned snapshot; apply execution budgets and return explicit continuation or unavailable coverage rather than partial silent success.

# Determinism

Pin the declared input editions, effective instant and cutoff. Order by Book, currency, applicable period, financial source identity. Compare canonical values, not display labels or wall-clock arrival. Keep effective history when later corrections arrive.

# Resource safety

Use safe Rust. Scope buffers to bounded pages and avoid write locks across owner calls. Use checked exact arithmetic where quantities apply, and release uncommitted resources on cancellation; reconcile dispatched effects before retrying.

# Errors

Separate InvalidInput, ScopeDenied, StaleRevision, Conflict, EvidenceMissing and OutcomeUnknown. Report definitive rejection separately from unresolved downstream state; never coerce ambiguity to completion or zero. Rejected transitions leave prior committed state unchanged.

# Serialization

Versioned boundary fields: `department_ref`, `book_ref`, `period`, `model_revision`, `posting_ref`. Keep stable scoped identifiers, explicit units and exact values without binary float conversion. For external dates retain governing zone/calendar where applicable. Unrecognized required evidence or enum revisions must not activate state.

# Testing

**Proposed; NotRun.** Charging, costing and finance (NotRun). At approved USD2.50 per accepted unit for C, the supported draft amount is USD15.00; no receipt means not posted. Legacy approved bill with a proposed entry remains a legacy response, not Ledger confirmation. For a USD90.00 pool, certified headcounts 2:1 yield Costing USD60.00/USD30.00; an equal-share USD45/USD45 legacy response stays compatible but does not qualify as headcount allocation. A per-line Costing record without final pool outcome remains incomplete. For this module, compare closure over `commitment_receipt.rs`, `department_dimension.rs`, `internal_charge_requirement.rs`, `recognised_financial_facts.rs`, `reconciliation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
