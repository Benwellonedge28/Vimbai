# Ownership

This file owns the proposed `communication::notification_request` contract within Projects: Hand redacted payload and stable request ID to Notifications; accepted request is not delivered.

Exact planned location: [pinned master](../../PROJECTS-DESIGN.md) line 2025; design only, not implementation or execution evidence.

# Does not own

This file does not own external regulatory or contractual decisions, payments, accounting recognition, ledger posting, user permissions, or physical assets. Cite an independently verified owner decision rather than manufacturing it in Projects.

# Invariants

Hand redacted payload and stable request ID to Notifications; accepted request is not delivered. For this family, intent is not delivery and cannot change qualified project status. Preserve the legacy design and source paths; this companion specifies a future implementation contract only.

Reconciliation rule: Notification request metadata identifies exact project revision, recipient reference and supplied outcome independently.

# Integration

```text
authorized project communication plan
   ↓
communication::notification_request
   ↓
Notifications or Projects read client
```

Proposed input: `ProjectCommunicationIntent`; result: `DeliveryRequestOrStatus`. Resolve current scoped authority and applicability before mutation, publication or exchange.

# Scalability

No semantic limit is imposed on eligible scoped records. Use bounded batches with stable request identity and backpressure. Resuming an admitted request must not create another external effect.

# Determinism

Use fixed scoped request identity, recipient, content and route inputs. Reconcile by owner receipt before retrying an uncertain external operation.

# Resource safety

Use safe Rust. Keep restricted payloads owned by the source; publish the minimum scoped references and avoid exposing private identifiers through errors or telemetry.

# Errors

Use stable typed states including DisclosureDenied / DeliveryUnknown. Missing, invalid, withheld and conflicting inputs are distinct; do not coerce them into success or zero.

# Serialization

Use additive schema evolution with explicit edition and these fields as applicable: request_id, plan_revision, destination_reference, purpose, classification. Preserve units and currency on numeric values. Reject unsupported state-changing semantics before creating an effect.

# Testing

File-specific proposed acceptance (NotRun): Notification N1 requested, no delivery result; present request recorded and delivery unknown.

Acceptance [M05](../../PROJECTS-PERFORMANCE-AND-INTEGRATION-ACCEPTANCE-115.md#m05) is **NotRun**. Apply the named fixture to this boundary, assert the module-specific rule above, then replay under the same input edition and verify no non-owner effect was created.
