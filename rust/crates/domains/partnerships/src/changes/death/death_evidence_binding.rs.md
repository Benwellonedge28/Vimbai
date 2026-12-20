<!-- Death Evidence Binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the death evidence binding contract for Partnerships `changes/death`. The pinned owner design declares `src/changes/death/death_evidence_binding.rs` at line 965.

# Does not own

This file does not own Book membership grants, Accounting recognition, ledger posting or transfer of money. It does not issue legal or tax determinations.

# Invariants

Receipt or valuation does not confer title; apply only the approved scope at valid time. Prior edition and pending disputes stay visible. For death evidence binding, require current scoped access plus source, edition and cutoff. Redact unnecessary protected fields before output; lack of evidence cannot count as a clean result.

# Integration

~~~text
approved partner event and valuation references
   ↓
Death Evidence Binding
   ↓
partner registry, Accounting and successor review
~~~

# Scalability

No semantic limit is imposed on eligible death evidence binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InterestRevisionConflict`, `ValuationUnqualified`, `SuccessionAuthorityMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `change_id`, `interest_revision`, `effective_interval`, `valuation_ref`, `affected_partner_set`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A valuation supports new terms on July 1 but the proposed transfer lacks approval; the June and July effective partner ledgers retain prior ownership and the proposal remains pending. For the death evidence binding boundary, assert the named invariant without changing owner state; record missing coverage separately.
