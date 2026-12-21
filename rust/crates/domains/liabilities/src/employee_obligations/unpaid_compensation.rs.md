<!-- Separate expected balance and independent settlement; planned design only, no implementation claimed. -->

# Ownership

This file owns separate expected balance and independent settlement for CompensationRef, qualified amounts and cash evidence.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

Observed cash can't clear full compensation without allocation

# Integration

~~~text
Scoped CompensationRef, qualified amounts and cash evidence
   ↓
Separate expected balance and independent settlement
   ↓
Authorized unpaid compensation review
~~~

# Scalability

Use scoped unpaid compensation indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous unpaid compensation status.

# Serialization

Versioned scope, CompensationRef, qualified amounts and cash evidence, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** Partial proof leaves authorized remaining scope.
