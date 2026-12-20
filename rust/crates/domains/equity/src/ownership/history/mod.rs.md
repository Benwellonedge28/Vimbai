<!-- Src Ownership History module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named history module interfaces, including `correction_history.rs`, `effective_history.rs`, `historical_position.rs`, `ownership_snapshot.rs`, `ownership_timeline.rs`. The pinned owner design declares `src/ownership/history/mod.rs` at line 406.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Equity terms, registered holdings, voting rights and Book permissions are distinct. Do not promote proposals, economic relationships or assumption data to active ownership. Expose the mapped local interfaces: `correction_history.rs`, `effective_history.rs`, `historical_position.rs`, `ownership_snapshot.rs`, `ownership_timeline.rs`. Importing the module commits nothing and changes no authority. Expose each previously verified child interface only in its declared role: `correction_history.rs`, `effective_history.rs`, `historical_position.rs`, `ownership_snapshot.rs`, `ownership_timeline.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved instrument terms and verified ownership relationships
   ↓
Src Ownership History module boundary
   ↓
scoped Equity register
~~~

# Scalability

No semantic limit is imposed on eligible ownership / history module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `HolderUnverified`, `EditionConflict`, `AuthorityDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `entity_id`, `instrument_edition`, `holder_ref`, `rights_revision`, `effective_date`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A share certificate draft and a proposed holder change do not increase verified shares or give access to the Book. In a synthetic composition fixture, import each previously qualified child (`correction_history.rs`, `effective_history.rs`, `historical_position.rs`, `ownership_snapshot.rs`, `ownership_timeline.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
