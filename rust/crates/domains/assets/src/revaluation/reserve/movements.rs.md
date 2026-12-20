<!-- Retain administrative reserve movement evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns retain administrative reserve movement evidence for ReserveOpRef and reporting cutoff.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

Cannot infer a committed balance change from candidate event alone

# Integration

~~~text
Scoped ReserveOpRef and reporting cutoff
   ↓
Retain administrative reserve movement evidence
   ↓
Authorized movements review
~~~

# Scalability

Use scoped movements indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous movements status.

# Serialization

Versioned scope, ReserveOpRef and reporting cutoff, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** Missing Ledger receipt leaves posting unknown.
