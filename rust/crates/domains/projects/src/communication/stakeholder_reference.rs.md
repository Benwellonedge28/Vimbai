<!-- Projects stakeholder reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `communication::stakeholder_reference` contract within Projects: Use verified role and authorized address reference; role alone does not authorize disclosure.

# Does not own

This file does not own external regulatory or contractual decisions, payments, accounting recognition, ledger posting, user permissions, or physical assets. Cite an independently verified owner decision rather than manufacturing it in Projects; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

# Invariants

Use verified role and authorized address reference; role alone does not authorize disclosure. For this family, intent is not delivery and cannot change qualified project status. Preserve the legacy design and source paths; this companion specifies a future implementation contract only.

# Integration

~~~text
authorized project communication plan
   ↓
Projects stakeholder reference contract
   ↓
Notifications or Projects read client
~~~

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

**Proposed; NotRun.** Review shared-plan revision A after revision B has been saved. Keep feedback in A’s history without applying it to B. Notifications may accept the request without any proof of delivery. Verify the stakeholder reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
