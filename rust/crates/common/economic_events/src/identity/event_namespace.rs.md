<!-- Producer and Book event namespace; planned design only, no implementation claimed. -->

# Ownership

This file owns qualifying the stable namespace applied to an original event identity.

# Does not own

This file does not own issuing Book permission or selecting source facts.

# Invariants

Producer and Book scope jointly distinguish source IDs. A profile change must preserve existing namespaced facts.

# Integration

~~~text
Scoped producer registration and original event reference
   ↓
Producer and Book event namespace
   ↓
Economic event admission
~~~

# Scalability

Index by scope and producer, not global source labels.

# Determinism

Pin identity schema and original scoped identity.

# Resource safety

Do not disclose matching IDs outside current scope.

# Errors

ScopeMismatch, UnknownProducer and AmbiguousIdentity differ.

# Serialization

Store Book, producer and stable original source reference separately.

# Testing

**Proposed; NotRun.** Two authorized producers use source ID 8 in two Books; results are different stable IDs and profile change grants no rights.
