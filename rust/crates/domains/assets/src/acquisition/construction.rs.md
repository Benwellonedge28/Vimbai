<!-- Administrative project acquisition facts; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative project acquisition facts for ProjectRef and accepted asset evidence.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

Milestone fact is not physical instruction or posting

# Integration

~~~text
Scoped ProjectRef and accepted asset evidence
   ↓
Administrative project acquisition facts
   ↓
Authorized construction review
~~~

# Scalability

Use scoped construction indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous construction status.

# Serialization

Versioned scope, ProjectRef and accepted asset evidence, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** Accepted project output remains unposted with journal text only.
