<!-- Audience-safe quality disclosure; planned design only, no implementation claimed. -->

# Ownership

This file owns reporting coverage and quality state allowed for the current reader.

# Does not own

This file does not own repairing source data or approval.

# Invariants

Valid integrity evidence is not completeness; disclosure checks are current and independent of cached metadata.

# Integration

~~~text
Coverage evidence and current read decision
   ↓
Audience-safe quality disclosure
   ↓
Preview and export
~~~

# Scalability

Use scoped coverage summary rather than all records.

# Determinism

Freeze coverage and policy revisions.

# Resource safety

On denial reveal no existence, title or row count.

# Errors

AccessDenied differs internally from IncompleteVerification.

# Serialization

Keep only authorized quality state and permitted reasons.

# Testing

**Proposed; NotRun.** A revoked reader gets no metadata; permitted reader sees incomplete despite intact bytes.
