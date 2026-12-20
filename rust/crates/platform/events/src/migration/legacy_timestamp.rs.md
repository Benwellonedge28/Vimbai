<!-- Migration / legacy timestamp; planned design only, no implementation claimed. -->

# Ownership

This file owns the legacy timestamp contract for Events `migration`. The planned target `src/migration/legacy_timestamp.rs` appears in the [pinned master](../../PLATFORM-EVENTS-DESIGN.md) at source line 2800.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states. No protected effect is executed here.

# Invariants

Do not erase prior failed attempts or upgrade status after migration. Incomplete, rejected or historical unverified fields remain explicit. Restore must qualify metadata, bytes and scoped references independently; simulation cannot trigger live dispatch. Preserve the original legacy timestamp source edition and compatible readers. A later revision cannot silently reinterpret an issued output or private audit history. This produces a local history or status view. Recording observed or derived metadata cannot publish, route, send, execute or qualify an external outcome.

# Integration

~~~text
scoped evidence, definitions and versioned operational records
   ↓
Migration / legacy timestamp
   ↓
authorization-preserving diagnostics and recovery review
~~~

# Scalability

No semantic limit is imposed on eligible legacy timestamp work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CompatibilityBlocked`, `EvidenceIncomplete`, `PolicyHeld`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `EventId`, `SchemaEdition`, `ArtifactRef`, `ReasonCode`, `Checkpoint`, `RetentionState`, `Completeness`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/migration/legacy_timestamp.rs, use an isolated fixture for this contract: Preserve the original legacy timestamp source edition and compatible readers. Keep the source cut fixed while crossing this file’s configured time, scope, or work boundary; do not change already qualified history.
