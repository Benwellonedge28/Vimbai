# Ownership

This file owns the proposed `integration::costing::mod` contract within Projects: Bind operational consumption to the Costing owner, not its calculations.

Exact planned location: [pinned master](../../../PROJECTS-DESIGN.md) line 2629; design only, not implementation or execution evidence.

# Does not own

This file does not own external regulatory or contractual decisions, payments, accounting recognition, ledger posting, user permissions, or physical assets. Cite an independently verified owner decision rather than manufacturing it in Projects.

# Invariants

Bind operational consumption to the Costing owner, not its calculations. For this family, handoff, external outcome and any financial effect remain distinct until owner-confirmed. Preserve the legacy design and source paths; this companion specifies a future implementation contract only.

Reconciliation rule: Cost calculation result and recognized project cost must carry distinct source identities. Exact direct child contracts: `cost_object_binding.rs`, `cost_outcome.rs`, `job_reference.rs`, `resource_consumption_fact.rs`.

# Integration

```text
Projects fact or authorized intent
   ↓
integration::costing::mod
   ↓
Costing owner port and authorized Projects read client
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

File-specific proposed acceptance (NotRun): Estimate 25 and actual 25 are numeric equals but retain different evidence labels.

Acceptance [M10](../../../PROJECTS-PERFORMANCE-AND-INTEGRATION-ACCEPTANCE-115.md#m10) is **NotRun**. Apply the named fixture to this boundary, assert the module-specific rule above, then replay under the same input edition and verify no non-owner effect was created.
