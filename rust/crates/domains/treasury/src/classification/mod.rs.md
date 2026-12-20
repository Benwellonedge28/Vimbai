<!-- Src Classification module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named classification module interfaces, including `account_category.rs`, `cash_category.rs`, `custom_classification.rs`, `exposure_category.rs`, `funding_category.rs`, `liquidity_category.rs`, `restriction_category.rs`, `treasury_taxonomy.rs`. The pinned owner design declares `src/classification/mod.rs` at line 265.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Separate mandate, institution, account ownership, exposure and verified authority. No protection, financial approval or banking right follows from a label. All existing Book types and unknown custom scopes use qualified extensions. Expose declared child interfaces: `account_category.rs`, `cash_category.rs`, `custom_classification.rs`, `exposure_category.rs`, `funding_category.rs`, `liquidity_category.rs`, `restriction_category.rs`, `treasury_taxonomy.rs`. Import is inert and cannot approve or move money. Expose each previously verified child interface only in its declared role: `account_category.rs`, `cash_category.rs`, `custom_classification.rs`, `exposure_category.rs`, `funding_category.rs`, `liquidity_category.rs`, `restriction_category.rs`, `treasury_taxonomy.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified treasury mandates, owner references and book scope
   ↓
Src Classification module boundary
   ↓
scoped treasury records and provider review
~~~

# Scalability

No semantic limit is imposed on eligible classification module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MandateMissing`, `ScopeMismatch`, `AccountUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `MandateRef`, `Scope`, `InstitutionId`, `AccountRef`, `EffectiveInterval`, `ClassificationEdition`, `SourceOwner`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An approved reference for Book A cannot be reused for Book B even with equal display institution. A lender reference is not an approval or funding receipt. In a synthetic composition fixture, import each previously qualified child (`account_category.rs`, `cash_category.rs`, `custom_classification.rs`, `exposure_category.rs`, `funding_category.rs`, `liquidity_category.rs`, `restriction_category.rs`, `treasury_taxonomy.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
