# Ownership

This file owns the lifecycle module surface contract for Payments `lifecycle`. The planned target `src/lifecycle/mod.rs` appears in the [pinned master](../../PAYMENTS-DESIGN.md) at pinned source line 463.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

Payments records evidence and does not move money. Do not hold credentials, create payment instructions, initiate authorization/capture, route transactions or perform settlement. Identity and capability registration do not establish funds movement. Expose declared child interfaces: `accounting_state.rs`, `allocation_state.rs`, `dispute_state.rs`, `lifecycle_context.rs`, `lifecycle_history.rs`, `observation_state.rs`, `provider_state.rs`, `reconciliation_state.rs`, `settlement_state.rs`, `synchronisation_state.rs`, `transition_evidence.rs`, `transition_validation.rs`, `verification_state.rs`. Import is inert and cannot approve or move money.

Statuses follow independent evidence: a local acknowledgment cannot cause authorized, settled or posted transitions.

# Integration

```text
authorized source owners and qualified record types
   ↓
lifecycle module surface
   ↓
scoped payment-evidence registry
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible lifecycle module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SourceUnqualified`, `CapabilityDenied`, `UnknownMethod`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RecordId`, `MethodKind`, `BookScope`, `OwnerRef`, `ProviderEdition`, `OriginalSourceRef`, `EvidenceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Record source acceptance for one synthetic receipt then supply settlement evidence separately. Acknowledgment alone leaves settlement unset; only owner evidence changes it.

Original acceptance context: Apply [L](../../PAYMENTS-ACCEPTANCE-158.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
