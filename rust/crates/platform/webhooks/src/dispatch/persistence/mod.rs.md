# Ownership

This file owns the dispatch / persistence module surface contract for Webhooks `dispatch/persistence`. The planned target `src/dispatch/persistence/mod.rs` appears in the [pinned master](../../../WEBHOOKS-DESIGN.md) at source line 1035.

Exact owning design pin: [rust/crates/platform/webhooks/WEBHOOKS-DESIGN.md:1035](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/webhooks/WEBHOOKS-DESIGN.md#L1035).

# Does not own

This file does not own event occurrence, business processing, permissions, cryptographic primitives, payment or ledger posting.

# Invariants

Transport response, receiver processing and business effects are separate facts. Only matching receiver-side evidence can confirm its handling. Expose the mapped local interfaces: `checkpoint_commit.rs`, `dispatch_transaction.rs`, `durable_dispatch_intent.rs`. Importing does not call a provider, dispatch delivery or apply effects.

**File-specific invariant:** Inert owner-local facade exposes durable intent record, checkpoint and supplied owner evidence descriptors. Import cannot execute or issue authority. Exact direct Rust child contracts: durable_dispatch_intent.rs, dispatch_transaction.rs, checkpoint_commit.rs. Direct owner-local child contracts: `checkpoint_commit.rs.md`, `dispatch_transaction.rs.md`, `durable_dispatch_intent.rs.md`.

# Integration

```text
durable event and scoped delivery intent
   ↓
dispatch / persistence module surface
   ↓
delivery outcome reconciliation
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible dispatch / persistence module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TransportUnknown`, `ReceiverUnconfirmed`, `SequenceBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `delivery_id`, `attempt_id`, `recipient_scope`, `transport_status`, `receiver_evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [W03](../../../WEBHOOKS-ACCEPTANCE-169.md#w03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two toy checkpoint reports share count, one missing intent-result mapping. Reader reports incomplete without committing.

Original acceptance trace: `rust/crates/platform/webhooks/WEBHOOKS-ACCEPTANCE-169.md#w03`. This is design qualification only; execution and owner acceptance remain NotRun.
