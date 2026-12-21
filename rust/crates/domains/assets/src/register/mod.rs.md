<!-- Expose distinct register read and admission contracts; planned design only, no implementation claimed. -->

# Ownership

This file owns expose distinct register read and admission contracts for ScopedOwnerCut and qualified register refs.

# Does not own

This file does not own cash execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Publish no posting status from matching journal text

# Integration

~~~text
Scoped ScopedOwnerCut and qualified register refs
   ↓
Expose distinct register read and admission contracts
   ↓
Authorized mod view
~~~

# Scalability

Page scoped mod with explicit budget and fixed evidence cutoff.

# Determinism

Freeze exact identifiers, owner versions and original digest before comparing evidence.

# Resource safety

Require current authorization to dereference scoped records; avoid foreign disclosures.

# Errors

EvidenceMissing or RevisionConflict preserves prior mod and scoped history.

# Serialization

Versioned scope, ScopedOwnerCut and qualified register refs, observation provenance and explicit outcome status.

# Testing

**Proposed; NotRun.** Asset register shows accepted item and unconfirmed posting separately.
