<!-- Read dated instrument terms without execution; planned design only, no implementation claimed. -->

# Ownership

This file owns read dated instrument terms without execution for Scoped InstrumentRef, dated terms and denomination.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

Reference is not issuance or position acquisition

# Integration

~~~text
Scoped Scoped InstrumentRef, dated terms and denomination
   ↓
Read dated instrument terms without execution
   ↓
Authorized instrument reference review
~~~

# Scalability

Use scoped instrument reference indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous instrument reference status.

# Serialization

Versioned scope, Scoped InstrumentRef, dated terms and denomination, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** Source schedules preserved with no invented FX.
