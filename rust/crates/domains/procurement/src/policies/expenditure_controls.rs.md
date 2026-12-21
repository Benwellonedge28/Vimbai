<!-- Qualify expenditure; planned design only, no implementation claimed. -->

# Ownership

This file owns Reference approval and funding constraints before order admission.

# Does not own

This file does not own Budget balance or allocation creation.

# Invariants

Approved need without purchase authority is demand only

# Integration

~~~text
Budget and authorization owners
   ↓
Qualify expenditure
   ↓
Order gate
~~~

# Scalability

Read scoped funding evidence once per intent

# Determinism

Bind to amount and effective cut

# Resource safety

No order or reservation before check

# Errors

Missing funding distinct from denial

# Serialization

Exact currency and qualified grant reference

# Testing

**Proposed; NotRun.** 12 approved items do not create order
