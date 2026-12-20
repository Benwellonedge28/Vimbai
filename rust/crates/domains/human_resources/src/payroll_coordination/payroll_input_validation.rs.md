<!-- Assignment-specific input provenance; planned design only, no implementation claimed. -->

# Ownership

This file owns reject aggregate-equal mismatched time evidence.

# Does not own

This file does not own admitting payroll entries or inferring entitlement.

# Invariants

W1/A1 approval cannot authorize equal hours on W1/A2.

# Integration

~~~text
Original approval and proposed worker-assignment input
   ↓
Assignment-specific input provenance
   ↓
Payroll input validator
~~~

# Scalability

Verify in scoped source batches.

# Determinism

Use stable worker/assignment references and exact cut.

# Resource safety

Do not accept equality-only reconciliation.

# Errors

AssignmentMismatch and ApprovalUnavailable.

# Serialization

Keep only qualified worker assignment and current approval ref.

# Testing

**Proposed; NotRun.** Switch A1 to A2 at same total; deny qualification.
