<!-- Effective packaging configuration reference; planned design only, no implementation claimed. -->

# Ownership

This file owns binding exact pack definition and applicable scope to qualified contextual conversion.

# Does not own

This file does not own changing stock or guessing count-per-carton.

# Invariants

Historical carton conversions use the original configuration edition. Variable package without qualified batch evidence fails.

# Integration

~~~text
Typed packaging quantity and approved package reference
   ↓
Effective packaging configuration reference
   ↓
Conversion engine
~~~

# Scalability

Resolve exact package, source edition and eligible batch.

# Determinism

Pin pack version and quantity evidence.

# Resource safety

Do not widen batch scope or update inventory.

# Errors

UnknownPackage, MissingBatch and ScopeConflict differ.

# Serialization

Record package edition, batch, exact per-container quantity and provenance.

# Testing

**Proposed; NotRun.** Three R1 cartons of 12 remain 36 even after R2 changes to 10.
