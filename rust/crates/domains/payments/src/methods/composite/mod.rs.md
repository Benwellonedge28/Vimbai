# Ownership

This file owns the methods / composite module surface contract for Payments `methods/composite`. The planned target `src/methods/composite/mod.rs` appears in the [pinned master](../../../PAYMENTS-DESIGN.md) at pinned source line 581.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

Payments records evidence and does not move money. Do not hold credentials, create payment instructions, initiate authorization/capture, route transactions or perform settlement. Identity and capability registration do not establish funds movement. Expose declared child interfaces: `custom_method.rs`, `mixed_currency_payment.rs`, `mixed_method_payment.rs`, `split_payment.rs`. Import is inert and cannot approve or move money.

Components of a composite observation retain their own method and evidence status; a confirmed component does not qualify all components.

# Integration

```text
authorized source owners and qualified record types
   ↓
methods / composite module surface
   ↓
scoped payment-evidence registry
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible methods / composite module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SourceUnqualified`, `CapabilityDenied`, `UnknownMethod`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RecordId`, `MethodKind`, `BookScope`, `OwnerRef`, `ProviderEdition`, `OriginalSourceRef`, `EvidenceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Record USD 20 independently confirmed cash and a USD 80 card acknowledgment. The summary reports 20 confirmed and 80 unresolved, not 100 confirmed.

Original acceptance context: Apply [L](../../../PAYMENTS-ACCEPTANCE-158.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
