<!-- Action item; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped action item boundary. Keep assignee and due date stable across reminders; verified closure is a distinct transition.

# Does not own

This file does not own external regulatory or contractual decisions, payments, accounting recognition, ledger posting, user permissions, or physical assets. Cite an independently verified owner decision rather than manufacturing it in Projects.

# Invariants

Keep assignee and due date stable across reminders; verified closure is a distinct transition. For this family, intent is not delivery and cannot change qualified project status. Preserve the legacy design and source paths; this companion specifies a future implementation contract only.

# Integration

~~~text
authorized project communication plan
   ↓
Action item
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

**Proposed; NotRun.** Exercise a qualified action item record followed by a minimal counterexample violating this rule: Keep assignee and due date stable across reminders; verified closure is a distinct transition. Assert changed references only on the allowed branch and no extra owner effects after replay.
