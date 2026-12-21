# Ownership

This file owns the signature binding contract for Events `envelopes/integrity`. The planned target `src/envelopes/integrity/signature_binding.rs` appears in the [pinned master](../../../PLATFORM-EVENTS-DESIGN.md) at source line 497.

Exact owning design pin: [rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md:497](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md#L497).

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Identity is qualified by source and scope; validate exact schema and conflicting metadata. Same identity and same immutable payload is repeat; same identity with changed payload conflicts. Use established integrity verification interfaces only, and preserve owner evidence status. Validate signature binding against named owner and approved requirements; integrity, scope, authenticity and completeness are separate results.

**File-specific invariant:** Evidence descriptor records an opaque independently provided integrity-result reference and source representation edition only; no signatures, keys, algorithm, cryptographic checking or data. Acceptance uses only inert synthetic records, never actual network, authority change, business effects or source migration.

# Integration

```text
approved producer and registered schema edition
   ↓
signature binding
   ↓
qualified event intake
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible signature binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SchemaUnsupported`, `ScopeMismatch`, `IdentityConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `EventId`, `ProducerId`, `Scope`, `EnvelopeEdition`, `SchemaRef`, `CausationRef`, `ObservedAt`, `RecordedAt`, `SourceReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [A](../../../EVENTS-ACCEPTANCE-156.md#a) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Envelope E1/v2 cites integrity evidence for v1. Report mismatch and no qualified provenance or delivery.

Original acceptance trace: `rust/crates/platform/events/EVENTS-ACCEPTANCE-156.md#a`. This is design qualification only; execution and owner acceptance remain NotRun.
