<!-- Reporting procurement expenditure contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the procurement expenditure contract for Reporting `operational/procurement`. The planned target `src/operational/procurement/procurement_expenditure.rs` appears in the pinned master at source line 1207.

# Does not own

This file does not own source mutations, Accounting recognition, Ledger posting, settlement, provider delivery, access grants, document engine or pure mathematics; no external dispatch, physical control, or financial effect.

# Invariants

Maintain each Book, institution and sector's chosen measures without embedding domain authority. Planned, observed, approved, accepted, paid and posted events remain different. Protect personal fields in reports and summaries. Carry procurement expenditure with the exact qualified operational / procurement record. Do not infer another scope, source revision or owner outcome.

# Integration

~~~text
qualified business-owner datasets
   ↓
Reporting procurement expenditure contract
   ↓
sector and Book reporting consumers
~~~

# Scalability

No semantic limit is imposed on eligible procurement expenditure work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceUnverified`, `OwnerScopeMismatch`, `DisclosureDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DatasetRef`, `Edition`, `SourceOwner`, `Scope`, `ApparentState`, `VerifiedStatus`, `AmountOrQuantity`, `DisclosurePolicy`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A report shows 10 dispatched, 7 accepted and 3 pending. Dispatch does not create accepted quantities, revenue or published assurance. Verify the procurement expenditure result tracks its own scoped evidence; an unavailable owner result stays unresolved.
