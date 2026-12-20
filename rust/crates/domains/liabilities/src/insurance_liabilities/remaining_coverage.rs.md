<!-- Classify remaining unqualified coverage basis as candidate; planned design only, no implementation claimed. -->

# Ownership

This file owns classify remaining unqualified coverage basis as candidate for CoverageEvidence and measurement cutoff.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

Legacy estimates don't supply explicit recognition facts

# Integration

~~~text
Scoped CoverageEvidence and measurement cutoff
   ↓
Classify remaining unqualified coverage basis as candidate
   ↓
Authorized remaining coverage review
~~~

# Scalability

Use scoped remaining coverage indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous remaining coverage status.

# Serialization

Versioned scope, CoverageEvidence and measurement cutoff, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** USD80 projection visible while qualification pending.
