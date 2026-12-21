# Ownership

This file owns the AMQP interpretation catalogue facade for exchange, queue and acknowledgement metadata. Exact planned target `rust/crates/platform/integrations/src/protocols/amqp/mod.rs` appears in the [pinned master](../../../INTEGRATIONS-DESIGN.md) at line 875 ([immutable owner pin](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md#L875)). Design-only; no runtime migration.

# Does not own

This file does not own physical transport, provider calls, external dispatch, live credentials, authority decisions, business mutation, financial meaning or ledger posting. It owns read-side interpretation of inert synthetic records only.

# Invariants

Declared exchange and queue labels, historical message reference and observed acknowledgement kind are distinct metadata. A matching label under another declared scope cannot identify the same message; an acknowledgement does not establish receiving-owner processing. The previously misplaced acknowledgement companion is retained exactly under its owner via reversible placement correction.

Exact local child design contracts: [exchange_mapping.rs](exchange_mapping.rs.md), [queue_binding.rs](queue_binding.rs.md), [acknowledgement_binding.rs](acknowledgement_binding.rs.md). No other local imports are implied.

# Integration

```text
Frozen external-format observation descriptor
   ↓
protocols / amqp / mod metadata contract
   ↓
Read-only integration catalogue and reconciliation consumer
```

# Scalability

No semantic limit is imposed on scoped historical observations; bound each review batch by configured resources, return explicit incomplete status with a continuation reference. Do not conflate missing observations with an empty complete result.

# Determinism

Pin declared exchange/queue scope labels, source edition and original message evidence; classify duplicates and mismatches without inferring a business result. No ambient timestamps or remote lookups qualify a historical record.

# Resource safety

Use safe Rust, checked lengths and immutable scoped source references; retain only necessary descriptor metadata within configured review budgets. No network, dispatch, credential processing or model mutation.

# Errors

ScopeMismatch, UnknownQueueLabel, AcknowledgementUnqualified, EvidenceConflict, BudgetExceeded. Report unresolved, conflict and invalid records distinctly; preserve source references, not silent substitutes.

# Serialization

Version declared exchange reference, queue label, source edition, message reference and reported acknowledgement category. Preserve absent, invalid and explicit zero distinctly; retain original identifiers and source edition without claiming owner outcome.

# Testing

**NotRun.** Local synthetic acceptance: Synthetic A1 in Q1 has a historical acknowledgement descriptor and no receiving-owner result; A2 in Q2 carries the same display label. Keep A1 and A2 distinct, A1 outcome unresolved, no delivery or operation. Also retain the scoped evidence separation in [I03](../../../INTEGRATIONS-ACCEPTANCE-169.md#i03); neither this companion nor the existing suite is evidence of implemented behavior.
