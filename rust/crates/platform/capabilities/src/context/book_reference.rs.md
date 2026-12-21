<!-- Book evidence scope; planned design only, no implementation claimed. -->

# Ownership

This file owns book evidence scope at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

Ready provider and premium does not override revoked Book grant.

# Integration

~~~text
Versioned capabilities owner evidence
   ↓
Book evidence scope
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant book reference evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and book evidence scope evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteBookReferenceEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: Ready provider and premium does not override revoked Book grant. Verify no new execution or external publication.
