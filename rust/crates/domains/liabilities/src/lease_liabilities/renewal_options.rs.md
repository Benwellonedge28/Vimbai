<!-- Keep option proposal separate from current liability basis; planned design only, no implementation claimed. -->

# Ownership

This file owns keep option proposal separate from current liability basis for OptionRef, terms and approved modification evidence.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

No automatic economic assumption or measurement

# Integration

~~~text
Scoped OptionRef, terms and approved modification evidence
   ↓
Keep option proposal separate from current liability basis
   ↓
Authorized renewal options review
~~~

# Scalability

Use scoped renewal options indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous renewal options status.

# Serialization

Versioned scope, OptionRef, terms and approved modification evidence, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** Missing election evidence preserves prior authorized basis.
