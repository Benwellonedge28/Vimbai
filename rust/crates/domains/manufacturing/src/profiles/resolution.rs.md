<!-- Resolve exactly one approved profile; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve exactly one approved profile for ProfileCandidates, scoped context and policy edition.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Ambiguous selection cannot authorize a release

# Integration

~~~text
Scoped ProfileCandidates, scoped context and policy edition
   ↓
Resolve exactly one approved profile
   ↓
Authorized resolution view
~~~

# Scalability

Index by scoped resolution key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for resolution.

# Resource safety

Validate Book scope before external joins; retain only authorized administrative evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, ProfileCandidates, scoped context and policy edition, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Two equally eligible profiles stay unresolved.
