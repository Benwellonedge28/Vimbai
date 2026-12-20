<!-- Track potential capitalize amount separately; planned design only, no implementation claimed. -->

# Ownership

This file owns track potential capitalize amount separately for ChargeRef, basis and authorized decision proof.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

No changes to principal until qualified owner effect

# Integration

~~~text
Scoped ChargeRef, basis and authorized decision proof
   ↓
Track potential capitalize amount separately
   ↓
Authorized interest capitalization review
~~~

# Scalability

Use scoped interest capitalization indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous interest capitalization status.

# Serialization

Versioned scope, ChargeRef, basis and authorized decision proof, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** Observed USD240 leaves components unchanged before allocation.
