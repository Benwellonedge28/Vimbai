<!-- Fail closed on unknown filter; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify known typed selection request.

# Does not own

This file does not own executing arbitrary filter code.

# Invariants

Unrecognized filter yields typed invalid result, never broader audience.

# Integration

~~~text
Scoped filter shape and registry edition
   ↓
Fail closed on unknown filter
   ↓
Subscription review
~~~

# Scalability

Validate bounded typed expression nodes.

# Determinism

Freeze registry edition and accepted shape.

# Resource safety

No executing arbitrary payload or fallback match-all.

# Errors

FilterUnsupported, FilterMalformed.

# Serialization

Preserve safe filter ID and typed validation result.

# Testing

**Proposed; NotRun.** Unknown filter shows no buffered payload or count.
