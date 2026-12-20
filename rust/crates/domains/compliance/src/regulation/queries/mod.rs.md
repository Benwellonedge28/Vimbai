<!-- Src Regulation Queries module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named queries module interfaces, including `historical_regulation_query.rs`, `regulation_filter.rs`, `regulation_query.rs`, `regulation_search.rs`. The pinned owner design declares `src/regulation/queries/mod.rs` at line 469.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Policy, applicable obligation, authority and owner interpretation remain distinct. Version source and temporal scope; do not provide actual regulatory or legal conclusions from a profile, label or fixture. Conflict or absent source requires review. Expose mapped local interfaces: `historical_regulation_query.rs`, `regulation_filter.rs`, `regulation_query.rs`, `regulation_search.rs`. Importing them does not activate policy or perform an external action. Expose each previously verified child interface only in its declared role: `historical_regulation_query.rs`, `regulation_filter.rs`, `regulation_query.rs`, `regulation_search.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved policy records and qualified institutional scope
   ↓
Src Regulation Queries module boundary
   ↓
scoped obligation review
~~~

# Scalability

No semantic limit is imposed on eligible regulation / queries module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApplicabilityUnknown`, `SourceNotQualified`, `InterpretationConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AuthorityRef`, `RequirementId`, `FrameworkEdition`, `Scope`, `EffectiveTime`, `InterpretationRef`, `ApplicabilityStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. The same control text appears in two framework editions needing different scopes. Without approved applicability and effective date neither qualifies a finding or grant. In a synthetic composition fixture, import each previously qualified child (`historical_regulation_query.rs`, `regulation_filter.rs`, `regulation_query.rs`, `regulation_search.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
