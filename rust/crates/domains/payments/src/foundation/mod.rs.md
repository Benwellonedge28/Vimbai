# Ownership

This file owns the foundation module surface contract for Payments `foundation`. The planned target `src/foundation/mod.rs` appears in the [pinned master](../../PAYMENTS-DESIGN.md) at source line 373.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

Payments records evidence and does not move money. Do not hold credentials, create payment instructions, initiate authorization/capture, route transactions or perform settlement. Identity and capability registration do not establish funds movement. Expose declared child interfaces: `book_context.rs`, `effective_time.rs`, `identifiers.rs`, `invariants.rs`, `organisation_context.rs`, `payment_context.rs`, `provenance.rs`, `validation.rs`, `version.rs`. Import is inert and cannot approve or move money.

Identity, effective time and edition are preserved independently from presentation; replay does not replace a source record timestamp with import time.

# Integration

```text
authorized source owners and qualified record types
   ↓
foundation module surface
   ↓
scoped payment-evidence registry
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible foundation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SourceUnqualified`, `CapabilityDenied`, `UnknownMethod`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RecordId`, `MethodKind`, `BookScope`, `OwnerRef`, `ProviderEdition`, `OriginalSourceRef`, `EvidenceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Replay synthetic record R1 observed at T1 with ingest at T2. Identifier and effective T1 remain identical across imports while stored ingest metadata retains T2.

Apply [L](../../PAYMENTS-ACCEPTANCE-158.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
