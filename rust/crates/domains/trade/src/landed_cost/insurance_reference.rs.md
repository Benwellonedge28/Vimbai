<!-- Reference insurance cost; planned design only, no implementation claimed. -->

# Ownership

This file owns Carry a scoped qualified premium component reference.

# Does not own

This file does not own Insurance underwriting, sale or claim.

# Invariants

Quoted premium is not actual qualified cost evidence

# Integration

~~~text
Insurance or bill owner
   ↓
Reference insurance cost
   ↓
Costing inputs
~~~

# Scalability

Page qualified components

# Determinism

Pin covered shipment and date

# Resource safety

No unrelated policies or sensitive insured details

# Errors

Unqualified quote presented as pending

# Serialization

Policy relation, exact currency and charge ref

# Testing

**Proposed; NotRun.** Quote alone never enters final costing
