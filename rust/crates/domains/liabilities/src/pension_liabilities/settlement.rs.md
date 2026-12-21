<!-- Record observed settlement and attribution evidence independently; planned design only, no implementation claimed. -->

# Ownership

This file owns record observed settlement and attribution evidence independently for SchemeObligationId, cash evidence and scoped result.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

Outcomes cannot be generated from schedule due dates

# Integration

~~~text
Scoped SchemeObligationId, cash evidence and scoped result
   ↓
Record observed settlement and attribution evidence independently
   ↓
Authorized settlement review
~~~

# Scalability

Use scoped settlement indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous settlement status.

# Serialization

Versioned scope, SchemeObligationId, cash evidence and scoped result, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** Partial evidence leaves remaining liability.
