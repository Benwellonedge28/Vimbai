# Ownership

This file owns the proposed `integration::budgeting::mod` contract within Projects: Send typed requests to Budgeting; Projects must not modify headroom directly.

Exact planned location: [pinned master](../../../PROJECTS-DESIGN.md) line 2636; design only, not implementation or execution evidence.

# Does not own

This file does not own external regulatory or contractual decisions, payments, accounting recognition, ledger posting, user permissions, or physical assets. Cite an independently verified owner decision rather than manufacturing it in Projects.

# Invariants

Send typed requests to Budgeting; Projects must not modify headroom directly. For this family, handoff, external outcome and any financial effect remain distinct until owner-confirmed. Preserve the legacy design and source paths; this companion specifies a future implementation contract only.

Reconciliation rule: Budget reference and observed actuals remain different independently versioned records. Exact direct child contracts: `budget_reference.rs`, `control_outcome.rs`, `control_request.rs`.

# Integration

```text
Projects fact or authorized intent
   ↓
integration::budgeting::mod
   ↓
Budgeting owner port and authorized Projects read client
```

Proposed input: `ExternalHandoff`; result: `OwnerOutcomeReference`. Resolve current scoped authority and applicability before mutation, publication or exchange.

# Scalability

No semantic limit is imposed on eligible scoped records. Use bounded batches with stable request identity and backpressure. Resuming an admitted request must not create another external effect.

# Determinism

Use fixed scoped request identity, recipient, content and route inputs. Reconcile by owner receipt before retrying an uncertain external operation.

# Resource safety

Use safe Rust. Keep restricted payloads owned by the source; publish the minimum scoped references and avoid exposing private identifiers through errors or telemetry.

# Errors

Use stable typed states including AuthorityUnavailable / OutcomeUnknown. Missing, invalid, withheld and conflicting inputs are distinct; do not coerce them into success or zero.

# Serialization

Use additive schema evolution with explicit edition and these fields as applicable: operation_id, link_id, scope, owner, source_revision, outcome_reference. Preserve units and currency on numeric values. Reject unsupported state-changing semantics before creating an effect.

# Testing

File-specific proposed acceptance (NotRun): Budget B1 is 100, observed actual 90; report separate kinds with source ids.

Acceptance [M10](../../../PROJECTS-PERFORMANCE-AND-INTEGRATION-ACCEPTANCE-115.md#m10) is **NotRun**. Apply the named fixture to this boundary, assert the module-specific rule above, then replay under the same input edition and verify no non-owner effect was created.
