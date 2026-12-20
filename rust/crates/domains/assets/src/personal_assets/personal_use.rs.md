<!-- Track usage separation without rewriting title; planned design only, no implementation claimed. -->

# Ownership

This file owns track usage separation without rewriting title for UseContextRef and AssetId.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

Use classification not legal ownership

# Integration

~~~text
Scoped UseContextRef and AssetId
   ↓
Track usage separation without rewriting title
   ↓
Authorized personal use review
~~~

# Scalability

Use scoped personal use indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous personal use status.

# Serialization

Versioned scope, UseContextRef and AssetId, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** Leased asset retains lease classification despite personal-use label.
