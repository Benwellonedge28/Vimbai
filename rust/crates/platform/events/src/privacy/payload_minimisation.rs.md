<!-- Privacy / payload minimisation; planned design only, no implementation claimed. -->

# Ownership

This file owns the payload minimisation contract for Events `privacy`. The planned target `src/privacy/payload_minimisation.rs` appears in the [pinned master](../../PLATFORM-EVENTS-DESIGN.md) at source line 1895.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states. No protected effect is executed here.

# Invariants

Evaluate only approved typed filter operations, with bounds and no arbitrary program or external probing. Apply authorization before metadata, matching and pagination. Expired grants cannot be reused to reveal protected source names or counts. Apply explicit purpose and current audience controls to payload minimisation. Protected existence, aggregate and attachment metadata cannot leak after denial. This produces a local history or status view. Recording observed or derived metadata cannot publish, route, send, execute or qualify an external outcome.

# Integration

~~~text
current scope and approved declarative filters
   ↓
Privacy / payload minimisation
   ↓
authorized projection and access review
~~~

# Scalability

No semantic limit is imposed on eligible payload minimisation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeDenied`, `PolicyUnavailable`, `UnsupportedFilter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ActorRef`, `Scope`, `DecisionRef`, `SchemaRef`, `PolicyEdition`, `Projection`, `Cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/privacy/payload_minimisation.rs, use an isolated fixture for this contract: Apply explicit purpose and current audience controls to payload minimisation. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
