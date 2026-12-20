<!-- Stable assignment proof in payroll wire shape; planned design only, no implementation claimed. -->

# Ownership

This file owns translate exact approved evidence IDs and quantity role.

# Does not own

This file does not own inventing admissible approval or financial receipt.

# Invariants

Match by W1/A1 and source edition, not equal hours reported on A2.

# Integration

~~~text
Original HR approved evidence plus schema version
   ↓
Stable assignment proof in payroll wire shape
   ↓
Payroll qualification intake
~~~

# Scalability

Map permitted primitives in bounded batches.

# Determinism

Verify ID, unit and canonical edition equality.

# Resource safety

No alias merge under changed scope.

# Errors

ApprovalScopeMismatch.

# Serialization

Keep producer receipt refs distinct from transport acknowledgments.

# Testing

**Proposed; NotRun.** A2 equal hours cannot reuse W1/A1 proof.
