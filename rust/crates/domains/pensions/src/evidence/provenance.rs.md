<!-- Keep original member reference lineage exact; planned design only, no implementation claimed. -->

# Ownership

This file owns keep original member reference lineage exact for SourceDigest and source owner mapping.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Do not align by balances alone

# Integration

~~~text
Scoped SourceDigest and source owner mapping
   ↓
Keep original member reference lineage exact
   ↓
Authorized provenance review
~~~

# Scalability

Page indexed provenance records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior provenance status and immutable history.

# Serialization

Versioned scope, SourceDigest and source owner mapping, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Same total after member swap still blocked.
