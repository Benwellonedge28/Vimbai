<!-- Credential prerequisite reference; planned design only, no implementation claimed. -->

# Ownership

This file owns verify required credential type and valid scope as input.

# Does not own

This file does not own issuing training certificate or assigning job.

# Invariants

Internal course completion cannot replace independently verified unexpired credential.

# Integration

~~~text
Role prerequisite and credential authority proof
   ↓
Credential prerequisite reference
   ↓
Roster qualification
~~~

# Scalability

Page exact configured prerequisite refs.

# Determinism

Pin role version and validity range.

# Resource safety

Check allowed status and no private details.

# Errors

CredentialEvidenceMissing.

# Serialization

Retain requirement, proof reference and qualification status.

# Testing

**Proposed; NotRun.** Course done with no current credential yields unresolved role.
