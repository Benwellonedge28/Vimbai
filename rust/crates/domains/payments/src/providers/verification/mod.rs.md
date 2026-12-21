# Ownership

This file owns the providers / verification module surface contract for Payments `providers/verification`. The planned target `src/providers/verification/mod.rs` appears in the [pinned master](../../../PAYMENTS-DESIGN.md) at source line 1028.

Exact repository placement verified against [pinned master](../../../PAYMENTS-DESIGN.md) line 1028 for `rust/crates/domains/payments/src/providers/verification/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

Payments records evidence and does not move money. Do not hold credentials, create payment instructions, initiate authorization/capture, route transactions or perform settlement. Identity and capability registration do not establish funds movement. Expose declared child interfaces: `capability_validation.rs`, `mapping_validation.rs`, `provider_conformance.rs`, `provider_identity_validation.rs`, `schema_validation.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: provider verification catalogue exposes recorded external review references without enrolling or authenticating a provider; direct owner interfaces are exactly provider_identity_validation.rs, capability_validation.rs, schema_validation.rs, mapping_validation.rs, provider_conformance.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `capability_validation.rs.md`, `mapping_validation.rs.md`, `provider_conformance.rs.md`, `provider_identity_validation.rs.md`, `schema_validation.rs.md`.

# Integration

```text
authorized source owners and qualified record types
   ↓
providers / verification module surface
   ↓
scoped payment-evidence registry
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible providers / verification module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SourceUnqualified`, `CapabilityDenied`, `UnknownMethod`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RecordId`, `MethodKind`, `BookScope`, `OwnerRef`, `ProviderEdition`, `OriginalSourceRef`, `EvidenceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic provider observations share label, one linked review reference and one missing; return distinct metadata and no provider interaction.

Case trace: [l](../../../PAYMENTS-ACCEPTANCE-158.md#l).

Apply [L](../../../PAYMENTS-ACCEPTANCE-158.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
