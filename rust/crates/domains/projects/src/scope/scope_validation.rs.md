<!-- No reuse across scope editions; planned design only, no implementation claimed. -->

# Ownership

This file owns validate exact protected proposal approval and visibility.

# Does not own

This file does not own approving or exporting inputs.

# Invariants

Revision A approval does not qualify B; unauthorized nested field remains undisclosed.

# Integration

~~~text
Versioned scope, approval and live reader grant
   ↓
No reuse across scope editions
   ↓
Protected command precheck
~~~

# Scalability

Check scoped fields in bounded traversal.

# Determinism

Bind approval digest to exact scope.

# Resource safety

Filter errors for protected detail.

# Errors

ApprovalScopeMismatch, DisclosureDenied.

# Serialization

Store owner refs and generalized decision.

# Testing

**Proposed; NotRun.** Replay A decision against B with private child field; deny both.
