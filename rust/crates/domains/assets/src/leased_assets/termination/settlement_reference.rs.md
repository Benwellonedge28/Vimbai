<!-- Read separately observed termination settlement; planned design only, no implementation claimed. -->

# Ownership

This file owns read separately observed termination settlement for LeaseEndRef and scoped CashOutcomeRef.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

Termination date does not prove cash movement

# Integration

~~~text
Scoped LeaseEndRef and scoped CashOutcomeRef
   ↓
Read separately observed termination settlement
   ↓
Authorized settlement reference review
~~~

# Scalability

Use scoped settlement reference indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous settlement reference status.

# Serialization

Versioned scope, LeaseEndRef and scoped CashOutcomeRef, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** USD300 quoted amount remains pending.
