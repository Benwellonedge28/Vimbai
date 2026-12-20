<!-- Require explicit scope for custom estimates; planned design only, no implementation claimed. -->

# Ownership

This file owns require explicit scope for custom estimates for CustomProvisionType, EvidenceCut and approved policy.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

Category not inference of probable status

# Integration

~~~text
Scoped CustomProvisionType, EvidenceCut and approved policy
   ↓
Require explicit scope for custom estimates
   ↓
Authorized custom provision review
~~~

# Scalability

Use scoped custom provision indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous custom provision status.

# Serialization

Versioned scope, CustomProvisionType, EvidenceCut and approved policy, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** Missing evidence keeps pending.
