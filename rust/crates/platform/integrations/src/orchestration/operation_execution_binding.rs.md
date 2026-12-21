# Ownership

This file owns the operation execution binding contract for Integrations `orchestration`. The planned target `src/orchestration/operation_execution_binding.rs` appears in the [pinned master](../../INTEGRATIONS-DESIGN.md) at source line 1325.

Exact owning design pin: [rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md:1325](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md#L1325).

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Separate durable local staging, external transport, provider processing and owner effect. Only separately confirmed Banking, ledger or domain results may upgrade the business state. For operation execution binding, record transport, receiver processing and owner effect separately, using the same scoped original operation. No independent effect can be inferred from status labels.

**File-specific invariant:** Owner-local read/record boundary preserves original operation intent descriptor and supplied observed run/effect result references separately, no execution. Keep original source identities, edition and supplied independent coverage separate from authority, execution or external outcome. No communication or protected data follows a catalogue read.

# Integration

```text
qualified application request and provider/owner evidence
   ↓
operation execution binding
   ↓
scoped reconciliation and authorized read consumers
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible operation execution binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `ConflictingReference`, `EffectUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `source_evidence_ref`, `external_reference`, `owner_effect_ref`, `outcome_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [I03](../../INTEGRATIONS-ACCEPTANCE-169.md#i03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two dummy operation records share completed label, one lacks independent owner-result reference. Reader displays distinct evidence with no scheduling.

Original acceptance trace: `rust/crates/platform/integrations/INTEGRATIONS-ACCEPTANCE-169.md#i03`. This is design qualification only; execution and owner acceptance remain NotRun.
