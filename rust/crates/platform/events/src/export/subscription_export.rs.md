# Ownership

This file owns the subscription export contract for Events `export`. The planned target `src/export/subscription_export.rs` appears in the [pinned master](../../PLATFORM-EVENTS-DESIGN.md) at source line 2728.

Exact repository placement verified against [pinned master](../../PLATFORM-EVENTS-DESIGN.md) line 2728 for `rust/crates/platform/events/src/export/subscription_export.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Do not erase prior failed attempts or upgrade status after migration. Incomplete, rejected or historical unverified fields remain explicit. Restore must qualify metadata, bytes and scoped references independently; simulation cannot trigger live dispatch. Carry subscription export with the exact qualified export record. Do not infer another scope, source revision or owner outcome.

Reconciliation rule: Subscription export metadata describes an inert catalogue record and its historical revision; not present authority or a transfer.

# Integration

```text
scoped evidence, definitions and versioned operational records
   ↓
subscription export
   ↓
authorization-preserving diagnostics and recovery review
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible subscription export work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CompatibilityBlocked`, `EvidenceIncomplete`, `PolicyHeld`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `EventId`, `SchemaEdition`, `ArtifactRef`, `ReasonCode`, `Checkpoint`, `RetentionState`, `Completeness`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Subscription S1/v1 has a historical active label while S1/v2 is retired; requested v1 retains historical label and asserts no current grant.

Case trace: [j](../../EVENTS-ACCEPTANCE-156.md#j).

Apply [J](../../EVENTS-ACCEPTANCE-156.md#j) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
