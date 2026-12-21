<!-- Src Reconciliation Preparation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named preparation module interfaces, including `closing_balance.rs`, `completeness_validation.rs`, `ledger_snapshot_selection.rs`, `opening_balance.rs`, `reconciliation_population.rs`, `statement_selection.rs`. The pinned owner design declares `src/reconciliation/preparation/mod.rs` at line 1427.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Require compatible tenant/account/currency, direction and semantics before scoring. Equal top candidates stay ambiguous. One-to-many or many-to-many groups must reconcile exact signed totals and prevent double allocation. Residuals stay explicit; do not post from a weak match. Expose declared child interfaces: `closing_balance.rs`, `completeness_validation.rs`, `ledger_snapshot_selection.rs`, `opening_balance.rs`, `reconciliation_population.rs`, `statement_selection.rs`. Import is inert and cannot approve or move money. Expose each previously verified child interface only in its declared role: `closing_balance.rs`, `completeness_validation.rs`, `ledger_snapshot_selection.rs`, `opening_balance.rs`, `reconciliation_population.rs`, `statement_selection.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified statements, book entries and approved match policy
   ↓
Src Reconciliation Preparation module boundary
   ↓
reconciliation decisions and exceptions
~~~

# Scalability

No semantic limit is imposed on eligible reconciliation / preparation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MatchAmbiguous`, `ResidualUnresolved`, `SourceUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CandidateId`, `StatementRowId`, `BookEntryId`, `AccountRef`, `Currency`, `ExactAmount`, `MatchEdition`, `OriginalSource`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two USD 30 statement rows share a reference; without independent distinguishing evidence no automatic choice is made. An existing accepted match prevents replay from assigning the same entry again. In a synthetic composition fixture, import each previously qualified child (`closing_balance.rs`, `completeness_validation.rs`, `ledger_snapshot_selection.rs`, `opening_balance.rs`, `reconciliation_population.rs`, `statement_selection.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
