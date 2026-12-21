<!-- Owner effect parity across versions; planned design only, no implementation claimed. -->

# Ownership

This file owns comparing step-to-receipt bindings exactly at migration.

# Does not own

This file does not own executing imported actions.

# Invariants

Same completed counts do not excuse swapped receipts; preserve immutable historical provenance.

# Integration

~~~text
Frozen manifests and migration map
   ↓
Owner effect parity across versions
   ↓
Version migration verifier
~~~

# Scalability

Stream ordered pairs.

# Determinism

Pin both versions and crosswalk.

# Resource safety

Keep imports inert; old remains active on mismatch.

# Errors

MissingMapping and ReceiptMismatch block migration.

# Serialization

Record scoped old/new step refs and evidence qualification.

# Testing

**Proposed; NotRun.** Swap two receipts preserving counts; activation blocked.
