# Ownership

This file owns the exhausted delivery contract for Events `dead_letter`. The planned target `src/dead_letter/exhausted_delivery.rs` appears in the [pinned master](../../PLATFORM-EVENTS-DESIGN.md) at source line 1626.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Do not erase prior failed attempts or upgrade status after migration. Incomplete, rejected or historical unverified fields remain explicit. Restore must qualify metadata, bytes and scoped references independently; simulation cannot trigger live dispatch. Keep exhausted delivery pinned to authorized edition, recipient scope and original operation. Record ordered attempts without deriving accepted delivery from addressing, dispatch or a generic receipt.

Exhaustion is a recorded terminal attempt outcome, not evidence of recipient failure or domain application.

# Integration

```text
scoped evidence, definitions and versioned operational records
   ↓
exhausted delivery
   ↓
authorization-preserving diagnostics and recovery review
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible exhausted delivery work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CompatibilityBlocked`, `EvidenceIncomplete`, `PolicyHeld`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `EventId`, `SchemaEdition`, `ArtifactRef`, `ReasonCode`, `Checkpoint`, `RetentionState`, `Completeness`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Three recorded attempts reached the configured review budget; the domain outcome remains unknown.

Apply [J](../../EVENTS-ACCEPTANCE-156.md#j) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
