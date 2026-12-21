<!-- Safe event trace identity linkage; planned design only, no implementation claimed. -->

# Ownership

This file owns bind request trace to stable scoped event record metadata.

# Does not own

This file does not own treating delivery attempt as new event.

# Invariants

Two identical scoped submissions represent one event but distinct attempt traces if retained.

# Integration

~~~text
Scoped event ID/digest and allowed trace context
   ↓
Safe event trace identity linkage
   ↓
Internal trace view
~~~

# Scalability

Use bounded per-event trace histories.

# Determinism

Do not use trace ID as semantic event ID.

# Resource safety

Strip unauthorized metadata from cross-scope diagnostics.

# Errors

TraceMalformed, ScopeMismatch.

# Serialization

Serialize opaque stable trace refs and original event ID.

# Testing

**Proposed; NotRun.** Two identical event attempts keep one event and no unauthorized trace disclosure.
