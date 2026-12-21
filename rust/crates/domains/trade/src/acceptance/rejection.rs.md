<!-- Retain rejection evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Preserve buyer rejection of named quantities.

# Does not own

This file does not own Returns initiation or credit issuance.

# Invariants

Rejected amount cannot count as accepted

# Integration

~~~text
Buyer inspection reference
   ↓
Retain rejection evidence
   ↓
Trade exceptions
~~~

# Scalability

Index exact affected lines

# Determinism

Keep both original and corrected evidence

# Resource safety

Reject overshoot before writing

# Errors

Wrong scope or excessive rejection

# Serialization

Exact units and disposition evidence

# Testing

**Proposed; NotRun.** Reject one held item and retain others
