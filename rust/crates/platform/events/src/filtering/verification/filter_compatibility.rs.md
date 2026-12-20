<!-- Filtering / filter compatibility; planned design only, no implementation claimed. -->

# Ownership

This file owns the filter compatibility contract for Events `filtering/verification`. The planned target `src/filtering/verification/filter_compatibility.rs` appears in the [pinned master](../../../PLATFORM-EVENTS-DESIGN.md) at source line 1039.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states. No protected effect is executed here.

# Invariants

Evaluate only approved typed filter operations, with bounds and no arbitrary program or external probing. Apply authorization before metadata, matching and pagination. Expired grants cannot be reused to reveal protected source names or counts. Qualify authorized filter compatibility at a stable snapshot and evidence cutoff; cancelled/incomplete traversal cannot prove complete data. This produces a local history or status view. Recording observed or derived metadata cannot publish, route, send, execute or qualify an external outcome.

# Integration

~~~text
current scope and approved declarative filters
   ↓
Filtering / filter compatibility
   ↓
authorized projection and access review
~~~

# Scalability

No semantic limit is imposed on eligible filter compatibility work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeDenied`, `PolicyUnavailable`, `UnsupportedFilter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ActorRef`, `Scope`, `DecisionRef`, `SchemaRef`, `PolicyEdition`, `Projection`, `Cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/filtering/verification/filter_compatibility.rs, use an isolated fixture for this contract: Qualify authorized filter compatibility at a stable snapshot and evidence cutoff; cancelled/incomplete traversal cannot prove complete data. Remove one independently qualifying reference; report unavailable, incomplete, or unknown rather than promoting readiness.
