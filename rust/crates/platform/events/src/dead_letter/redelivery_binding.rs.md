# Ownership

This file owns the redelivery binding contract for Events `dead_letter`. The planned target `src/dead_letter/redelivery_binding.rs` appears in the [pinned master](../../PLATFORM-EVENTS-DESIGN.md) at source line 1631.

Exact owning design pin: [rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md:1631](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md#L1631).

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Do not erase prior failed attempts or upgrade status after migration. Incomplete, rejected or historical unverified fields remain explicit. Restore must qualify metadata, bytes and scoped references independently; simulation cannot trigger live dispatch. Keep redelivery binding pinned to authorized edition, recipient scope and original operation. Record ordered attempts without deriving accepted delivery from addressing, dispatch or a generic receipt.

**File-specific invariant:** Historical redelivery descriptor references original dead-letter item and candidate redelivery identity, no replay or actual send. This is inert proposed record metadata, not an actual operation, permission decision or source migration.

# Integration

```text
scoped evidence, definitions and versioned operational records
   ↓
redelivery binding
   ↓
authorization-preserving diagnostics and recovery review
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible redelivery binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CompatibilityBlocked`, `EvidenceIncomplete`, `PolicyHeld`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `EventId`, `SchemaEdition`, `ArtifactRef`, `ReasonCode`, `Checkpoint`, `RetentionState`, `Completeness`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [J](../../EVENTS-ACCEPTANCE-156.md#j) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** D1 historical redelivery requested and no result, D2 no redelivery record. Retain distinct status labels.

Original acceptance trace: `rust/crates/platform/events/EVENTS-ACCEPTANCE-156.md#j`. This is design qualification only; execution and owner acceptance remain NotRun.
