<!-- Retain historical amount with distinct qualification state; planned design only, no implementation claimed. -->

# Ownership

This file owns retain historical amount with distinct qualification state for ProvisionId, estimate and evidence grade.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

Legacy computed state not owner confirmation

# Integration

~~~text
Scoped ProvisionId, estimate and evidence grade
   ↓
Retain historical amount with distinct qualification state
   ↓
Authorized provision record review
~~~

# Scalability

Use scoped provision record indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous provision record status.

# Serialization

Versioned scope, ProvisionId, estimate and evidence grade, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** USD80 projected while explicit probability missing.
