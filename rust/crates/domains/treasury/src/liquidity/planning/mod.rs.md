<!-- Src Liquidity Planning interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `contingency_funding_plan.rs`, `funding_gap.rs`, `liquidity_plan.rs`, `liquidity_priority.rs`, `liquidity_requirements.rs`. The pinned owner design declares `src/liquidity/planning/mod.rs` at line 416.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Preserve currency and distinguish booked, restricted, independently available and hypothetical cash. Internal movements are plan/records only; no bank instructions or transfer execution. Aggregate lending and group pooling by explicit authority and accounting basis. Expose declared child interfaces: `contingency_funding_plan.rs`, `funding_gap.rs`, `liquidity_plan.rs`, `liquidity_priority.rs`, `liquidity_requirements.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `contingency_funding_plan.rs`, `funding_gap.rs`, `liquidity_plan.rs`, `liquidity_priority.rs`, `liquidity_requirements.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified Banking balances and internal position evidence
   ↓
Src Liquidity Planning interface composition
   ↓
Treasury liquidity and planning review
~~~

# Scalability

No semantic limit is imposed on eligible liquidity / planning module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AvailabilityUnknown`, `RestrictionUnverified`, `CurrencyMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CashPositionId`, `Scope`, `AccountRef`, `Currency`, `RestrictionRef`, `ExactAmount`, `OwnerReceipt`, `AvailableStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD 100 available, EUR 100 restricted and USD 50 expected remain distinct. A pooled total or an internal status marked completed cannot report funds transferred or available. For this module, compare closure over `contingency_funding_plan.rs`, `funding_gap.rs`, `liquidity_plan.rs`, `liquidity_priority.rs`, `liquidity_requirements.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
