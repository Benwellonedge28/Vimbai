<!-- Scoped capability approval references; planned design only, no implementation claimed. -->

# Ownership

This file owns validating that approval evidence matches a particular capability invocation.

# Does not own

This file does not own granting access, assigning roles or creating entitlements.

# Invariants

A ready provider and premium plan cannot replace authorization. Pending approval or revoked Book membership cannot qualify invocation.

# Integration

~~~text
Original invocation and owner decision references
   ↓
Scoped capability approval references
   ↓
Protected capability admission
~~~

# Scalability

Resolve exact refs without enumerating other scopes.

# Determinism

Bind Book, operation, semantic revision and decision version.

# Resource safety

Disclose no capability-specific data before authority check.

# Errors

ApprovalPending, ApprovalScopeMismatch and Revoked distinct internally.

# Serialization

Store policy revision and scoped approval ref, not raw subject data.

# Testing

**Proposed; NotRun.** Revoke a Book role after premium activation; admission blocks and leaks no protected metadata.
