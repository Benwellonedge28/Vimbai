<!-- Recheck delegated planning authority; planned design only, no implementation claimed. -->

# Ownership

This file owns recheck delegated planning authority for ActorRef, policy revision and approved scope.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Revoked authority cannot release successor work plans

# Integration

~~~text
Scoped ActorRef, policy revision and approved scope
   ↓
Recheck delegated planning authority
   ↓
Authorized actor view
~~~

# Scalability

Index by scoped actor key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for actor.

# Resource safety

Validate Book scope before external joins; retain only authorized administrative evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, ActorRef, policy revision and approved scope, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Revocation holds plan on new request.
