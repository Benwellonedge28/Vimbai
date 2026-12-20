<!-- Exact request revision binding; planned design only, no implementation claimed. -->

# Ownership

This file owns reject stale evidence attached to newer service request.

# Does not own

This file does not own mutating historic accepted quantities.

# Invariants

Receipt for Q rev2 cannot qualify Q rev3 even if amounts match.

# Integration

~~~text
Prior and current request editions and receipt scope
   ↓
Exact request revision binding
   ↓
Acceptance check
~~~

# Scalability

Lookup exact revisions by original ID.

# Determinism

Compare edition and beneficiary before adopting proof.

# Resource safety

Historical accepted qty remains unchanged.

# Errors

RevisionMismatch.

# Serialization

Persist mismatched evidence in authorized review only.

# Testing

**Proposed; NotRun.** Rev2 replay cannot affect rev3.
