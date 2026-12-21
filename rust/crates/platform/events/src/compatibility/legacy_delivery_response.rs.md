<!-- Legacy Delivery Response; planned design only, no implementation claimed. -->

# Ownership

This file owns the legacy delivery response contract for Events `compatibility`. The pinned owner design declares `src/compatibility/legacy_delivery_response.rs` at line 2830.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Do not erase prior failed attempts or upgrade status after migration. Incomplete, rejected or historical unverified fields remain explicit. Restore must qualify metadata, bytes and scoped references independently; simulation cannot trigger live dispatch. Keep legacy delivery response pinned to authorized edition, recipient scope and original operation. Record ordered attempts without deriving accepted delivery from addressing, dispatch or a generic receipt.

# Integration

~~~text
scoped evidence, definitions and versioned operational records
   ↓
Legacy Delivery Response
   ↓
authorization-preserving diagnostics and recovery review
~~~

# Scalability

No semantic limit is imposed on eligible legacy delivery response work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CompatibilityBlocked`, `EvidenceIncomplete`, `PolicyHeld`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `EventId`, `SchemaEdition`, `ArtifactRef`, `ReasonCode`, `Checkpoint`, `RetentionState`, `Completeness`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** An export with a correctly encoded event but a missing referenced checkpoint cannot qualify full recovery. A preserved legacy status still displays under legacy semantics; no live message is emitted. At this module boundary, assert: Do not erase prior failed attempts or upgrade status after migration. Incomplete, rejected or historical unverified fields remain explicit. Restore must qualify metadata, bytes and scoped references independently; simulation cannot trigger live dispatch. Keep legacy delivery response pinned to authorized edition, recipient scope and original operation. Record ordered attempts without deriving accepted delivery from addressing, dispatch or a generic receipt.
