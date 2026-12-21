<!-- Publish typed work-time facts independently of payroll; planned design only, no implementation claimed. -->

# Ownership

This file owns Publish typed work-time facts independently of payroll.

# Does not own

This file does not own Physical operations, equipment control, legal clearance, posting or financial settlement.

# Invariants

Approved correction cannot directly rewrite payment history

# Integration

~~~text
Qualified duty evidence and authority refs
   ↓
Publish typed work-time facts independently of payroll
   ↓
Payroll input review
~~~

# Scalability

Index scoped overtime input references and paginate under one verified cut and bounded working set

# Determinism

Pin owner issuance, exact edition and original operation before comparing overtime input evidence

# Resource safety

Validate scope and current access before exposing any overtime input metadata; Safe Rust only

# Errors

Missing, stale or mismatched overtime input proof is explicit and cannot produce a verified outcome

# Serialization

Typed Book, independent owner and scoped overtime input reference plus exact evidence cut

# Testing

**Proposed; NotRun.** Time correction creates related input, keeps prior payroll intact
