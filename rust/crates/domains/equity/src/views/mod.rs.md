<!-- Src Views module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named views module interfaces, including `capital_position.rs`, `distribution_position.rs`, `equity_position.rs`, `ownership_position.rs`, `reserve_position.rs`, `retained_earnings_position.rs`. The pinned owner design declares `src/views/mod.rs` at line 1369.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Financial recognition and tax determinations remain separately owned and require evidence. Reports preserve cutoff and do not turn proposed or legacy states into verified values. Expose the mapped local interfaces: `capital_position.rs`, `distribution_position.rs`, `equity_position.rs`, `freshness/`, `historical/`, `ownership_position.rs`, `reserve_position.rs`, `retained_earnings_position.rs`, `statements/`. Importing the module commits nothing and changes no authority. Expose each previously verified child interface only in its declared role: `capital_position.rs`, `distribution_position.rs`, `equity_position.rs`, `ownership_position.rs`, `reserve_position.rs`, `retained_earnings_position.rs`. Importing the group dispatches no work.

# Integration

~~~text
verified register facts and scoped review
   ↓
Src Views module boundary
   ↓
Accounting, Ledger Services receipt lookup and authorized views
~~~

# Scalability

No semantic limit is imposed on eligible views module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PostingUnknown`, `PolicyUnqualified`, `DisclosureDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `register_event_ref`, `recognition_ref`, `posting_receipt_ref`, `report_revision`, `scope_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A dividend declaration appears in an approved report, but the posting receipt is unresolved. The report must not label it posted or settled. In a synthetic composition fixture, import each previously qualified child (`capital_position.rs`, `distribution_position.rs`, `equity_position.rs`, `ownership_position.rs`, `reserve_position.rs`, `retained_earnings_position.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
