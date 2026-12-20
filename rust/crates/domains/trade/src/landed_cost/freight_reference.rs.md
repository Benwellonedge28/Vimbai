<!-- Reference freight evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Link admitted freight observation to shipment and cost scope.

# Does not own

This file does not own Logistics operations, provider billing, or payment.

# Invariants

Do not count cost twice under invoice and freight aliases

# Integration

~~~text
Logistics and billing reference owners
   ↓
Reference freight evidence
   ↓
Costing request builder
~~~

# Scalability

Index accepted source correlation

# Determinism

Deduplicate stable qualified charge IDs

# Resource safety

Keep original transport docs outside the module

# Errors

Duplicate provenance conflicts

# Serialization

Charge ref and attribution lines

# Testing

**Proposed; NotRun.** Same charge observed twice counts once
