<!-- Keep community records scoped to Book and rights type; planned design only, no implementation claimed. -->

# Ownership

This file owns keep community records scoped to book and rights type for CommunityAssetId and qualified use ref.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

Do not infer ownership from community usage

# Integration

~~~text
Scoped CommunityAssetId and qualified use ref
   ↓
Keep community records scoped to Book and rights type
   ↓
Authorized community assets review
~~~

# Scalability

Use scoped community assets indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous community assets status.

# Serialization

Versioned scope, CommunityAssetId and qualified use ref, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** Owned and leased evidence preserved independently.
