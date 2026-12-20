<!-- Qualify purchase evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Record price basis for purchase lines.

# Does not own

This file does not own FX rate or reporting currency measurement.

# Invariants

Preserve original currency and independent conversion evidence

# Integration

~~~text
Purchases owner qualified amount
   ↓
Qualify purchase evidence
   ↓
Landed cost preparation
~~~

# Scalability

Use exact line streams

# Determinism

Freeze price edition

# Resource safety

Do not substitute gross invoice for accepted basis

# Errors

Missing scope or currency stays unresolved

# Serialization

Exact Money, units, and purchase receipt

# Testing

**Proposed; NotRun.** USD25 bill cannot replace qualified USD22.50 basis
