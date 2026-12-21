<!-- Src Cost Accumulation composition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the declared module boundary and its named canonical children: `accumulation_period.rs`, `accumulation_reconciliation.rs`, `accumulation_rule.rs`, `accumulation_scope.rs`, `accumulation_snapshot.rs`, `activity_attribution.rs`, `attribution_evidence.rs`, `attribution_rule.rs`, `attribution_validation.rs`, `causal_attribution.rs`, `cost_accumulation.rs`, `cost_attribution.rs`, `cost_rollup.rs`, `cumulative_cost.rs`, `direct_attribution.rs`, `incremental_accumulation.rs`, `resource_attribution.rs`, `shared_cost_attribution.rs`. The pinned owner design declares `src/cost_accumulation/mod.rs` at line 790.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Capture exactly once per qualified source component and costing purpose; a correction references its predecessor. Source existence, capture acknowledgement and durable owner commitment are distinct. Declare only these mapped child interfaces: `accumulation_period.rs`, `accumulation_reconciliation.rs`, `accumulation_rule.rs`, `accumulation_scope.rs`, `accumulation_snapshot.rs`, `activity_attribution.rs`, `attribution_evidence.rs`, `attribution_rule.rs`, `attribution_validation.rs`, `causal_attribution.rs`, `cost_accumulation.rs`, `cost_attribution.rs`, `cost_rollup.rs`, `cumulative_cost.rs`, `direct_attribution.rs`, `incremental_accumulation.rs`, `resource_attribution.rs`, `shared_cost_attribution.rs`. Registration does not execute work. Preserve child authority for `accumulation_period.rs`, `accumulation_reconciliation.rs`, `accumulation_rule.rs`, `accumulation_scope.rs`, `accumulation_snapshot.rs`, `activity_attribution.rs`, `attribution_evidence.rs`, `attribution_rule.rs`, `attribution_validation.rs`, `causal_attribution.rs`, `cost_accumulation.rs`, `cost_attribution.rs`, `cost_rollup.rs`, `cumulative_cost.rs`, `direct_attribution.rs`, `incremental_accumulation.rs`, `resource_attribution.rs`, `shared_cost_attribution.rs`; declaring these interfaces does not accept a record or create an owner effect.

# Integration

~~~text
approved source-evidence owners
   ↓
Src Cost Accumulation composition contract
   ↓
cost accumulation and reporting
~~~

# Scalability

No semantic limit is imposed on legitimate cost accumulation module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`SourceMissing`, `SourceConflict`, `DuplicateSource`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `SourceRef`, `SourceRevision`, `ComponentId`, `BookId`, `Currency`, `ExactAmount`, `OperationId`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** **NotRun.** Capture USD 20 from one accepted source component twice, then correct it to USD 22. The net eligible cost is USD 22, with both revisions visible; the retry never adds USD 20 again. Independently exercise the boundary with `accumulation_period.rs`, `accumulation_reconciliation.rs`, `accumulation_rule.rs`, `accumulation_scope.rs`, `accumulation_snapshot.rs`, `activity_attribution.rs`, `attribution_evidence.rs`, `attribution_rule.rs`, `attribution_validation.rs`, `causal_attribution.rs`, `cost_accumulation.rs`, `cost_attribution.rs`, `cost_rollup.rs`, `cumulative_cost.rs`, `direct_attribution.rs`, `incremental_accumulation.rs`, `resource_attribution.rs`, `shared_cost_attribution.rs`. Remove a prerequisite from the synthetic manifest: report incomplete data without substituting a different child result or creating a source effect.
