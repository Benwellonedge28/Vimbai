<!-- Privacy / event data classification; planned design only, no implementation claimed. -->

# Ownership

This file owns the event data classification contract for Events `privacy`. The planned target `src/privacy/event_data_classification.rs` appears in the [pinned master](../../PLATFORM-EVENTS-DESIGN.md) at source line 1894.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states. No protected effect is executed here.

# Invariants

Evaluate only approved typed filter operations, with bounds and no arbitrary program or external probing. Apply authorization before metadata, matching and pagination. Expired grants cannot be reused to reveal protected source names or counts. Preserve event data classification with exact unit, scope, basis and time cutoff. Unknown or noncomparable inputs remain separate from verified zero. This produces a local history or status view. Recording observed or derived metadata cannot publish, route, send, execute or qualify an external outcome.

# Integration

~~~text
current scope and approved declarative filters
   ↓
Privacy / event data classification
   ↓
authorized projection and access review
~~~

# Scalability

No semantic limit is imposed on eligible event data classification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeDenied`, `PolicyUnavailable`, `UnsupportedFilter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ActorRef`, `Scope`, `DecisionRef`, `SchemaRef`, `PolicyEdition`, `Projection`, `Cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/privacy/event_data_classification.rs, use an isolated fixture for this contract: Preserve event data classification with exact unit, scope, basis and time cutoff. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
