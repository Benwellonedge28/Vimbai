<!-- Index qualified profiles by scope; planned design only, no implementation claimed. -->

# Ownership

This file owns index qualified profiles by scope for ScopedProfileId and recorded version.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Global labels cannot select another Book's administrative profile

# Integration

~~~text
Scoped ScopedProfileId and recorded version
   ↓
Index qualified profiles by scope
   ↓
Authorized registry view
~~~

# Scalability

Index by scoped registry key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for registry.

# Resource safety

Validate Book scope before external joins; retain only authorized administrative evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, ScopedProfileId and recorded version, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Same label in two Books is resolved separately.
