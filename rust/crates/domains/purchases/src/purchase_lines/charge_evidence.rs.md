<!-- Qualify charges once; planned design only, no implementation claimed. -->

# Ownership

This file owns Associate scoped shared charge allocation with purchase lines.

# Does not own

This file does not own Payment or tax authority.

# Invariants

Allocated parts must equal exact authorized charge; embedded charges excluded

# Integration

~~~text
Approved charge proof and original line basis
   ↓
Qualify charges once
   ↓
Matching and accounting review
~~~

# Scalability

Stream per allocation group with bounded workspace

# Determinism

Use stable line order and exact approved distribution

# Resource safety

No unrelated currency netting

# Errors

Duplicate embedded charge conflicts

# Serialization

Charge ID, currency and exact per-line parts

# Testing

**Proposed; NotRun.** 0.01 plus0.02 equals0.03 once
