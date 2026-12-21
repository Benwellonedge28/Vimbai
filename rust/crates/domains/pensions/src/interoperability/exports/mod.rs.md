<!-- Src Interoperability Exports module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named exports module interfaces, including `benefit_export.rs`, `contribution_export.rs`, `historical_export.rs`, `member_export.rs`, `regulatory_data_export.rs`, `scheme_export.rs`. The pinned owner design declares `src/interoperability/exports/mod.rs` at line 2249.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Restored records are not writer authority. Preserve exact source identity and original operation across retries and cutover. Expose only mapped local interfaces: `actuarial_data_export.rs`, `benefit_export.rs`, `contribution_export.rs`, `historical_export.rs`, `member_export.rs`, `regulatory_data_export.rs`, `scheme_export.rs`. Importing the module does not advance a business state. Expose each previously verified child interface only in its declared role: `benefit_export.rs`, `contribution_export.rs`, `historical_export.rs`, `member_export.rs`, `regulatory_data_export.rs`, `scheme_export.rs`. Importing the group dispatches no work.

# Integration

~~~text
scoped legacy records with checkpoint and overlay provenance
   ↓
Src Interoperability Exports module boundary
   ↓
migration, recovery and verification owners
~~~

# Scalability

No semantic limit is imposed on eligible interoperability / exports module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SourceLinkMismatch`, `StaleWriter`, `CommitUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_identity`, `target_identity`, `original_operation_id`, `writer_epoch`, `resume_cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Record counts agree but two members' balances were swapped; block cutover. A replay after losing a committed reply must return the original allocation without a second change. In a synthetic composition fixture, import each previously qualified child (`benefit_export.rs`, `contribution_export.rs`, `historical_export.rs`, `member_export.rs`, `regulatory_data_export.rs`, `scheme_export.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
