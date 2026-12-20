<!-- Src Goodwill Allocation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named allocation module interfaces, including `allocation_reconciliation.rs`, `existing_partner_entitlement.rs`, `gaining_ratio.rs`, `incoming_partner_premium.rs`, `outgoing_partner_entitlement.rs`, `sacrificing_ratio.rs`. The pinned owner design declares `src/goodwill/allocation/mod.rs` at line 1141.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Receipt or valuation does not confer title; apply only the approved scope at valid time. Prior edition and pending disputes stay visible. Expose the mapped local interfaces: `allocation_reconciliation.rs`, `existing_partner_entitlement.rs`, `gaining_ratio.rs`, `incoming_partner_premium.rs`, `outgoing_partner_entitlement.rs`, `sacrificing_ratio.rs`. Merely importing the module performs no persistence, notification or payment. Expose each previously verified child interface only in its declared role: `allocation_reconciliation.rs`, `existing_partner_entitlement.rs`, `gaining_ratio.rs`, `incoming_partner_premium.rs`, `outgoing_partner_entitlement.rs`, `sacrificing_ratio.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved partner event and valuation references
   ↓
Src Goodwill Allocation module boundary
   ↓
partner registry, Accounting and successor review
~~~

# Scalability

No semantic limit is imposed on eligible goodwill / allocation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InterestRevisionConflict`, `ValuationUnqualified`, `SuccessionAuthorityMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `change_id`, `interest_revision`, `effective_interval`, `valuation_ref`, `affected_partner_set`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A valuation supports new terms on July 1 but the proposed transfer lacks approval; the June and July effective partner ledgers retain prior ownership and the proposal remains pending. In a synthetic composition fixture, import each previously qualified child (`allocation_reconciliation.rs`, `existing_partner_entitlement.rs`, `gaining_ratio.rs`, `incoming_partner_premium.rs`, `outgoing_partner_entitlement.rs`, `sacrificing_ratio.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
