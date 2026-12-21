<!-- Retain attributed cost proposal; planned design only, no implementation claimed. -->

# Ownership

This file owns retain attributed cost proposal for BasisAmount and qualified cost-source refs.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

A cost estimate doesn't authorize recognition or debt

# Integration

~~~text
Scoped BasisAmount and qualified cost-source refs
   ↓
Retain attributed cost proposal
   ↓
Authorized borrowing costs review
~~~

# Scalability

Use scoped borrowing costs indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous borrowing costs status.

# Serialization

Versioned scope, BasisAmount and qualified cost-source refs, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** Financial outcome remains unconfirmed.
