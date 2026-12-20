<!-- Qualified hours handoff by original assignment; planned design only, no implementation claimed. -->

# Ownership

This file owns provide exact approved evidence references to Payroll.

# Does not own

This file does not own computing or paying actual wages.

# Invariants

A1 approval only supports A1; equal aggregate on A2 remains unadmitted.

# Integration

~~~text
Exact approved time proofs
   ↓
Qualified hours handoff by original assignment
   ↓
Payroll input validator
~~~

# Scalability

Batch by scope/worker and assignment.

# Determinism

Pin source and approval cuts.

# Resource safety

Don't expose other assignments in conflict.

# Errors

AssignmentEvidenceMismatch.

# Serialization

Carry original owner ID and duration.

# Testing

**Proposed; NotRun.** Swap source assignment and no qualified input.
