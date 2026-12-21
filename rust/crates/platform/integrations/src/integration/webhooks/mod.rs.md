# Ownership

This file owns the Webhooks provider-interpretation facade for four distinct historical record types. Exact planned target `rust/crates/platform/integrations/src/integration/webhooks/mod.rs` appears in the [pinned master](../../../INTEGRATIONS-DESIGN.md) at line 2419 ([immutable owner pin](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md#L2419)). Design-only; no runtime migration.

# Does not own

This file does not own physical transport, provider calls, external dispatch, live credentials, authority decisions, business mutation, financial meaning or ledger posting. It owns read-side interpretation of inert synthetic records only.

# Invariants

Inbound and outbound observation references, payload-format projection and recorded provider receipt are independent metadata; none implies another kind or grants authority. Events owns internal publication, Webhooks owns lifecycle, Integrations owns only provider-specific historical interpretation. No independent webhook engine, external invocation or delivery.

Exact local child design contracts: [inbound_webhook_binding.rs](inbound_webhook_binding.rs.md), [outbound_webhook_binding.rs](outbound_webhook_binding.rs.md), [provider_payload_mapping.rs](provider_payload_mapping.rs.md), [delivery_receipt_binding.rs](delivery_receipt_binding.rs.md). No other local imports are implied.

# Integration

```text
Frozen external-format observation descriptor
   ↓
integration / webhooks / mod metadata contract
   ↓
Read-only integration catalogue and reconciliation consumer
```

# Scalability

No semantic limit is imposed on scoped historical observations; bound each review batch by configured resources, return explicit incomplete status with a continuation reference. Do not conflate missing observations with an empty complete result.

# Determinism

Pin original source observation, mapping edition and receipt reference; classify each evidence type without replacing unknown stages. No ambient timestamps or remote lookups qualify a historical record.

# Resource safety

Use safe Rust, checked lengths and immutable scoped source references; retain only necessary descriptor metadata within configured review budgets. No network, dispatch, credential processing or model mutation.

# Errors

ObservationUnknown, MappingEditionMismatch, ReferenceConflict, ReceiptUnqualified, BudgetExceeded. Report unresolved, conflict and invalid records distinctly; preserve source references, not silent substitutes.

# Serialization

Version original event reference, mapping edition, direction classification, provider receipt kind and independent owner-result status. Preserve absent, invalid and explicit zero distinctly; retain original identifiers and source edition without claiming owner outcome.

# Testing

**NotRun.** Local synthetic acceptance: Synthetic W1 inbound record and W2 outbound record have matching display labels but distinct original IDs. W2 has provider-accepted label with no owner outcome. Keep direction, mapping edition and receipt separate; no delivery or mutation. Also retain the scoped evidence separation in [I03](../../../INTEGRATIONS-ACCEPTANCE-169.md#i03); neither this companion nor the existing suite is evidence of implemented behavior.
