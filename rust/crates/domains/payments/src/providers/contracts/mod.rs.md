# Ownership

This file owns the providers / contracts module surface contract for Payments `providers/contracts`. The planned target `src/providers/contracts/mod.rs` appears in the [pinned master](../../../PAYMENTS-DESIGN.md) at source line 1002.

Exact planned location: [pinned master](../../../PAYMENTS-DESIGN.md) line 1002; design only, not implementation or execution evidence.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

Payments records evidence and does not move money. Do not hold credentials, create payment instructions, initiate authorization/capture, route transactions or perform settlement. Identity and capability registration do not establish funds movement. Expose declared child interfaces: `dispute_contract.rs`, `event_contract.rs`, `refund_contract.rs`, `settlement_contract.rs`, `statement_contract.rs`, `transaction_contract.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: Provider descriptor facade preserves each independently observed capability edition without treating it as an accepted operation. Exact direct child contracts: `dispute_contract.rs`, `event_contract.rs`, `refund_contract.rs`, `settlement_contract.rs`, `statement_contract.rs`, `transaction_contract.rs`.

# Integration

```text
authorized source owners and qualified record types
   ↓
providers / contracts module surface
   ↓
scoped payment-evidence registry
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible providers / contracts module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SourceUnqualified`, `CapabilityDenied`, `UnknownMethod`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RecordId`, `MethodKind`, `BookScope`, `OwnerRef`, `ProviderEdition`, `OriginalSourceRef`, `EvidenceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Providers X and Y share a display label but distinct IDs, retain both descriptors without producing execution state.

Apply [L](../../../PAYMENTS-ACCEPTANCE-158.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
