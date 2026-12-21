<!-- Keep noncash assessment and financial result separate; planned design only, no implementation claimed. -->

# Ownership

This file owns keep noncash assessment and financial result separate for AssessmentRef and optional owner posting ID.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

No Ledger promotion from rating

# Integration

~~~text
Scoped AssessmentRef and optional owner posting ID
   ↓
Keep noncash assessment and financial result separate
   ↓
Authorized assessment review
~~~

# Scalability

Use scoped assessment indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous assessment status.

# Serialization

Versioned scope, AssessmentRef and optional owner posting ID, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** Approval with no durable entry shows unposted.
