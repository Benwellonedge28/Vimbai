<!-- Context validation; planned design only, no implementation claimed. -->

# Ownership

This file owns Validate dimensions against one trusted scope.

# Does not own

This file does not own Grant issuance or profile configuration.

# Invariants

Reject mismatched Book, tenant or customer before loading terms

# Integration

~~~text
Scoped sales envelope
   ↓
Context validation
   ↓
Policy resolver
~~~

# Scalability

Validate envelope once per request; recheck at mutation fence

# Determinism

Fixed precedence tenant then Book then relationship

# Resource safety

Discard untrusted claims on error

# Errors

Invalid context distinct internally from missing owner evidence

# Serialization

Typed missing and unresolved tags

# Testing

**Proposed; NotRun.** Change only tenant ID and verify no quote read
