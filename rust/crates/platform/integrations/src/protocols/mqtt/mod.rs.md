# Ownership

This file owns the MQTT interpretation catalogue facade over inert topic, message and reported delivery descriptors. Exact planned target `rust/crates/platform/integrations/src/protocols/mqtt/mod.rs` appears in the [pinned master](../../../INTEGRATIONS-DESIGN.md) at line 869 ([immutable owner pin](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md#L869)). Design-only; no runtime migration.

# Does not own

This file does not own physical transport, provider calls, external dispatch, live credentials, authority decisions, business mutation, financial meaning or ledger posting. It owns read-side interpretation of inert synthetic records only.

# Invariants

A declared topic label, source-message reference and historical delivery observation remain separate. Changed source edition cannot become an identical record simply because topic labels agree; reported receipt is not a business effect. No subscription, publishing or broker contact is performed.

Exact local child design contracts: [topic_mapping.rs](topic_mapping.rs.md), [message_binding.rs](message_binding.rs.md), [delivery_semantics.rs](delivery_semantics.rs.md). No other local imports are implied.

# Integration

```text
Frozen external-format observation descriptor
   ↓
protocols / mqtt / mod metadata contract
   ↓
Read-only integration catalogue and reconciliation consumer
```

# Scalability

No semantic limit is imposed on scoped historical observations; bound each review batch by configured resources, return explicit incomplete status with a continuation reference. Do not conflate missing observations with an empty complete result.

# Determinism

Pin source scope, topic descriptor edition, original message identity and observed receipt kind; classify conflicting evidence without inferring a new effect. No ambient timestamps or remote lookups qualify a historical record.

# Resource safety

Use safe Rust, checked lengths and immutable scoped source references; retain only necessary descriptor metadata within configured review budgets. No network, dispatch, credential processing or model mutation.

# Errors

ScopeMismatch, ObservationUnknown, EditionMismatch, ReceiptUnqualified, BudgetExceeded. Report unresolved, conflict and invalid records distinctly; preserve source references, not silent substitutes.

# Serialization

Version topic label reference, message reference, source edition, recorded delivery category and independent owner evidence status. Preserve absent, invalid and explicit zero distinctly; retain original identifiers and source edition without claiming owner outcome.

# Testing

**NotRun.** Local synthetic acceptance: Synthetic M1 at T1/V1 repeats the same source ID with identical representation, while M2 has T1/V2 and a receipt label only. Preserve distinct source editions and owner outcome unknown for M2; no publish, subscription or action. Also retain the scoped evidence separation in [I02](../../../INTEGRATIONS-ACCEPTANCE-169.md#i02); neither this companion nor the existing suite is evidence of implemented behavior.
