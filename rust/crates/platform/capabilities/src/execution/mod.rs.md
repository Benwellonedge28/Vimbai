# Ownership

This file owns the execution module surface contract for Capabilities `execution`. The planned target `src/execution/mod.rs` appears in the [pinned master](../../CAPABILITIES-DESIGN.md) at source line 1597.

Exact repository placement verified against [pinned master](../../CAPABILITIES-DESIGN.md) line 1597 for `rust/crates/platform/capabilities/src/execution/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment.

# Invariants

Accept only registered internal typed capabilities, never arbitrary executable content. Capability request or message receipt is not independent domain completion. Expose the mapped local interfaces: `batch_support.rs`, `cancellation_support.rs`, `compatibility.rs`, `execution_mode.rs`, `execution_profile.rs`, `execution_requirements.rs`, `operation_class.rs`, `provider_binding.rs`, `readiness.rs`, `side_effects.rs`, `streaming_support.rs`. Importing has no payment, authority, activation or execution side effects.

Reconciliation rule: The execution facade names local capability descriptor and evidence interfaces, with no execution triggered by importing it. Requested capability and external owner outcome remain distinct.

Exact direct planned child contracts: `batch_support.rs.md`, `cancellation_support.rs.md`, `compatibility.rs.md`, `execution_mode.rs.md`, `execution_profile.rs.md`, `execution_requirements.rs.md`, `operation_class.rs.md`, `provider_binding.rs.md`, `readiness.rs.md`, `side_effects.rs.md`, `streaming_support.rs.md`.

# Integration

```text
approved registered business capability and typed request
   ↓
execution module surface
   ↓
authorized independent domain owner
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible execution module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CapabilityUnqualified`, `InputInvalid`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capability_id`, `operation_id`, `input_contract`, `scope_id`, `effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A synthetic capability request descriptor R lists two items, while an independently supplied outcome report references only one. Facade exposes both records and unresolved status without scheduling or running anything.

Case trace: [c06](../../CAPABILITIES-ACCEPTANCE-168.md#c06).

Apply [C06](../../CAPABILITIES-ACCEPTANCE-168.md#c06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
