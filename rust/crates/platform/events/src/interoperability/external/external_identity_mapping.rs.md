# Ownership

This file owns the external identity mapping contract for Events `interoperability/external`. The planned target `src/interoperability/external/external_identity_mapping.rs` appears in the [pinned master](../../../PLATFORM-EVENTS-DESIGN.md) at source line 2519.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Do not erase prior failed attempts or upgrade status after migration. Incomplete, rejected or historical unverified fields remain explicit. Restore must qualify metadata, bytes and scoped references independently; simulation cannot trigger live dispatch. Preserve the original external identity mapping source edition and compatible readers. A later revision cannot silently reinterpret an issued output or private audit history.

Record external identifier mappings with namespace and edition, not display-name equivalence.

# Integration

```text
scoped evidence, definitions and versioned operational records
   ↓
external identity mapping
   ↓
authorization-preserving diagnostics and recovery review
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible external identity mapping work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CompatibilityBlocked`, `EvidenceIncomplete`, `PolicyHeld`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `EventId`, `SchemaEdition`, `ArtifactRef`, `ReasonCode`, `Checkpoint`, `RetentionState`, `Completeness`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): External names A and B both map display label Invoice; they remain distinct identities until explicit mapping evidence.

Apply [J](../../../EVENTS-ACCEPTANCE-156.md#j) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
