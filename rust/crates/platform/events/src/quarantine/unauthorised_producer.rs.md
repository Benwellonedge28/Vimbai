<!-- Quarantine / unauthorised producer; planned design only, no implementation claimed. -->

# Ownership

This file owns the unauthorised producer contract for Events `quarantine`. The planned target `src/quarantine/unauthorised_producer.rs` appears in the [pinned master](../../PLATFORM-EVENTS-DESIGN.md) at source line 1654.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states. No protected effect is executed here.

# Invariants

Do not erase prior failed attempts or upgrade status after migration. Incomplete, rejected or historical unverified fields remain explicit. Restore must qualify metadata, bytes and scoped references independently; simulation cannot trigger live dispatch. Carry unauthorised producer with the exact qualified quarantine record. Do not infer another scope, source revision or owner outcome. This is local history or status metadata only. Nothing here sends, routes, applies a downstream effect, or proves independent business acceptance.

# Integration

~~~text
scoped evidence, definitions and versioned operational records
   ↓
Quarantine / unauthorised producer
   ↓
authorization-preserving diagnostics and recovery review
~~~

# Scalability

No semantic limit is imposed on eligible unauthorised producer work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CompatibilityBlocked`, `EvidenceIncomplete`, `PolicyHeld`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `EventId`, `SchemaEdition`, `ArtifactRef`, `ReasonCode`, `Checkpoint`, `RetentionState`, `Completeness`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/quarantine/unauthorised_producer.rs, use an isolated fixture for this contract: Carry unauthorised producer with the exact qualified quarantine record. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
