<!-- Reconcile import row identities incrementally; planned design only, no implementation claimed. -->

# Ownership

This file owns reconcile import row identities incrementally for ImportId, source scope, holder mapping and batch cut.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

Report progress by immutable checkpoint; equal quantity totals are insufficient

# Integration

~~~text
Scoped ImportId, source scope, holder mapping and batch cut
   ↓
Reconcile import row identities incrementally
   ↓
Authorized bulk registration review
~~~

# Scalability

Index scoped bulk registration at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior bulk registration unchanged.

# Serialization

Versioned scope, ImportId, source scope, holder mapping and batch cut, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** Wrong stable issuer prevents candidate publication.
