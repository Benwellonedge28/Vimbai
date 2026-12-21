# Ownership

This file owns the resource selector contract for Webhooks `filtering/selectors`. The planned target `src/filtering/selectors/resource_selector.rs` appears in the [pinned master](../../../WEBHOOKS-DESIGN.md) at source line 690.

Exact planned placement: [pinned master](../../../WEBHOOKS-DESIGN.md) at source line 690; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own event occurrence, business processing, permissions, cryptographic primitives, payment or ledger posting.

# Invariants

Keep immutable source ID, scope and version. Use approved integrity and authentication library interfaces only, with restricted payload projection; validation does not make receiver processing true. For resource selector, use scoped operational bounds and sanitized observations; preserve durable work and report incomplete processing explicitly.

Reconciliation rule: A local resource-selector descriptor identifies the declared record kind separately from observed matching records.

# Integration

```text
qualified source event and permitted recipient projection
   ↓
resource selector
   ↓
approved transport boundary
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible resource selector work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EnvelopeInvalid`, `SchemaUnsupported`, `ProjectionDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `event_id`, `envelope_version`, `recipient_scope`, `payload_edition`, `evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Read hypothetical selector for document metadata and fixture containing one record of unavailable kind; preserve selector and unresolved match.

Apply [W02](../../../WEBHOOKS-ACCEPTANCE-169.md#w02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
