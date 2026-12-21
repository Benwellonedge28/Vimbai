<!-- Record sourced observed hours by exact activity stage; planned design only, no implementation claimed. -->

# Ownership

This file owns Record sourced observed hours by exact activity stage.

# Does not own

This file does not own Physical operations, equipment control, legal clearance, posting or financial settlement.

# Invariants

Hands-on duration and wait aren't restoration completion or payment

# Integration

~~~text
Qualified work timeline and actor refs
   ↓
Record sourced observed hours by exact activity stage
   ↓
Labor evidence export
~~~

# Scalability

Index scoped labour activity evidence references and paginate under one verified cut and bounded working set

# Determinism

Pin owner issuance, exact edition and original operation before comparing labour activity evidence evidence

# Resource safety

Validate scope and current access before exposing any labour activity evidence metadata; Safe Rust only

# Errors

Missing, stale or mismatched labour activity evidence proof is explicit and cannot produce a verified outcome

# Serialization

Typed Book, independent owner and scoped labour activity evidence reference plus exact evidence cut

# Testing

**Proposed; NotRun.** 20 diagnosis,40 repair,30 wait with no release
