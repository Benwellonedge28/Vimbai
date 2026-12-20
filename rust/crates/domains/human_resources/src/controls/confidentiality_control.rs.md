<!-- Current authorization precedes HR output; planned design only, no implementation claimed. -->

# Ownership

This file owns enforce viewer purpose and field constraints.

# Does not own

This file does not own exporting or granting new access.

# Invariants

Revoked access blocks resume of prepared output; no names, counts or links emitted.

# Integration

~~~text
Current permission and staged output scope
   ↓
Current authorization precedes HR output
   ↓
Private read gate
~~~

# Scalability

Validate per page before rendering rows.

# Determinism

Pin audience and schema with current grant separately.

# Resource safety

Don't expose existence following deny.

# Errors

DisclosureDenied, PurposeMismatch.

# Serialization

Persist internal safe reason outside user query result.

# Testing

**Proposed; NotRun.** Revoke after staging and inspect leak-free refusal.
