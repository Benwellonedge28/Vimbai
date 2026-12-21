<!-- Integration operation; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `integration::integration_operation` contract within Projects: Persist one scoped request identity and effect intent before dispatch and use the same key on recovery. The pinned owner design declares `src/integration/integration_operation.rs` at line 2617.

# Does not own

This file does not own external regulatory or contractual decisions, payments, accounting recognition, ledger posting, user permissions, or physical assets. Cite an independently verified owner decision rather than manufacturing it in Projects.

# Invariants

Persist one scoped request identity and effect intent before dispatch and use the same key on recovery. For this family, handoff, external outcome and any financial effect remain distinct until owner-confirmed. Preserve the legacy design and source paths; this companion specifies a future implementation contract only.

# Integration

~~~text
Projects fact or authorized intent
   ↓
Integration operation
   ↓
owning authority port and Projects intake
~~~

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

**Proposed; NotRun.** NotRun. Budgeting records a transaction entry then fails before aggregate update. Projects retains original operation identity, separates uncertain materialized state from confirmed result, and performs lookup or independent reconciliation before any re-submission. For integration operation, run the following synthetic assertion without contacting real owners or providers: Omit the matching acceptance from a dispatched-and-accepted fixture. The result retains dispatch as qualified evidence without implying stock acceptance, title or accounting posting.
