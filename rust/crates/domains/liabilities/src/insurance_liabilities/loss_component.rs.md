<!-- Retain reviewed loss component without booking; planned design only, no implementation claimed. -->

# Ownership

This file owns retain reviewed loss component without booking for AssessmentId and explicit probability qualification.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

Missing evidence blocks new recognition

# Integration

~~~text
Scoped AssessmentId and explicit probability qualification
   ↓
Retain reviewed loss component without booking
   ↓
Authorized loss component review
~~~

# Scalability

Use scoped loss component indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous loss component status.

# Serialization

Versioned scope, AssessmentId and explicit probability qualification, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** Legacy modeled USD80 remains compatibility only.
