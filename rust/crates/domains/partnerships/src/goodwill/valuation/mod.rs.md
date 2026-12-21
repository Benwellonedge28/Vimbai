<!-- Src Goodwill Valuation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src goodwill valuation module surface and declared child composition, including `agreed_value.rs`, `average_profit_binding.rs`, `capitalisation_binding.rs`, `super_profit_binding.rs`, `valuation_evidence.rs`, `valuation_provider_binding.rs`. The pinned owner design declares `src/goodwill/valuation/mod.rs` at line 1132.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Receipt or valuation does not confer title; apply only the approved scope at valid time. Prior edition and pending disputes stay visible. Expose the mapped local interfaces: `agreed_value.rs`, `average_profit_binding.rs`, `capitalisation_binding.rs`, `super_profit_binding.rs`, `valuation_evidence.rs`, `valuation_provider_binding.rs`. Merely importing the module performs no persistence, notification or payment. Keep the previously verified interfaces `agreed_value.rs`, `average_profit_binding.rs`, `capitalisation_binding.rs`, `super_profit_binding.rs`, `valuation_evidence.rs`, `valuation_provider_binding.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
approved partner event and valuation references
   ↓
Src Goodwill Valuation composition boundary
   ↓
partner registry, Accounting and successor review
~~~

# Scalability

No semantic limit is imposed on eligible goodwill / valuation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InterestRevisionConflict`, `ValuationUnqualified`, `SuccessionAuthorityMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `change_id`, `interest_revision`, `effective_interval`, `valuation_ref`, `affected_partner_set`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A valuation supports new terms on July 1 but the proposed transfer lacks approval; the June and July effective partner ledgers retain prior ownership and the proposal remains pending. Exercise the composition with the verified neighboring interfaces `agreed_value.rs`, `average_profit_binding.rs`, `capitalisation_binding.rs`, `super_profit_binding.rs`, `valuation_evidence.rs`, `valuation_provider_binding.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
