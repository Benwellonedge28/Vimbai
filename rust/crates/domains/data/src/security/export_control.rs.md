<!-- Current dataset export audience; planned design only, no implementation claimed. -->

# Ownership

This file owns verifying current scope and field release eligibility for an exact export.

# Does not own

This file does not own granting access, publication or dispatch.

# Invariants

Generation permission does not authorize subsequent retrieval or export after revocation.

# Integration

~~~text
Scoped request and current authority
   ↓
Current dataset export audience
   ↓
Authorized exporter
~~~

# Scalability

Stream only approved fields under budget.

# Determinism

Freeze edition and observed current decision.

# Resource safety

Return no titles, content or counts on denial.

# Errors

AudienceRevoked and ExportScopeDenied differ internally.

# Serialization

Store minimal authorized audit and exact policy/edition references.

# Testing

**Proposed; NotRun.** Revoke after generation; cached export and metadata stay unavailable.
