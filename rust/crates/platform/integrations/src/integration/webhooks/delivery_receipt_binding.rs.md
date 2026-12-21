# Ownership

This file owns the provider-specific historical receipt interpretation descriptor for Webhooks integration. Exact planned target `rust/crates/platform/integrations/src/integration/webhooks/delivery_receipt_binding.rs` appears in the [pinned master](../../../INTEGRATIONS-DESIGN.md) at line 2423 ([immutable owner pin](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md#L2423)). Design-only; no runtime migration.

# Does not own

This file does not own physical transport, provider calls, external dispatch, live credentials, authority decisions, business mutation, financial meaning or ledger posting. It owns read-side interpretation of inert synthetic records only.

# Invariants

Retain the original scoped delivery request reference, observed provider result kind, source format edition and independent receiving-owner evidence pointer. A recorded acknowledgement must not establish owner processing or business effect. A conflicting receipt for a different request is not admissible evidence; this companion makes no provider call.

# Integration

```text
Frozen external-format observation descriptor
   ↓
integration / webhooks / delivery_receipt_binding metadata contract
   ↓
Read-only integration catalogue and reconciliation consumer
```

# Scalability

No semantic limit is imposed on scoped historical observations; bound each review batch by configured resources, return explicit incomplete status with a continuation reference. Do not conflate missing observations with an empty complete result.

# Determinism

Pin supplied receipt reference, original request reference and source edition; report conflicting observations separately and retain historical evidence. No ambient timestamps or remote lookups qualify a historical record.

# Resource safety

Use safe Rust, checked lengths and immutable scoped source references; retain only necessary descriptor metadata within configured review budgets. No network, dispatch, credential processing or model mutation.

# Errors

ReceiptUnknown, OriginalReferenceMismatch, ScopeMismatch, SchemaEditionUnknown, BudgetExceeded. Report unresolved, conflict and invalid records distinctly; preserve source references, not silent substitutes.

# Serialization

Version receipt observation ID, original request reference, source edition, reported outcome kind and independently supplied owner-evidence status. Preserve absent, invalid and explicit zero distinctly; retain original identifiers and source edition without claiming owner outcome.

# Testing

**NotRun.** Local synthetic acceptance: Synthetic Q1 has historical provider acknowledgement R1 and no receiver evidence. Q2 references R1 with another original scope. Q1 remains provider-acknowledged and owner outcome unknown; Q2 is a reference mismatch, with zero effects. Also retain the scoped evidence separation in [I03](../../../INTEGRATIONS-ACCEPTANCE-169.md#i03); neither this companion nor the existing suite is evidence of implemented behavior.
