<!-- Verify independently owned payroll evidence reads and original receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns Verify independently owned payroll evidence reads and original receipt.

# Does not own

This file does not own Physical operations, equipment control, legal clearance, posting or financial settlement.

# Invariants

Matching amount with wrong Book or changed digest not accepted

# Integration

~~~text
Payroll owner receipt and exact scoped operation
   ↓
Verify independently owned payroll evidence reads and original receipt
   ↓
Payroll evidence audit
~~~

# Scalability

Index scoped reconciliation references and paginate under one verified cut and bounded working set

# Determinism

Pin owner issuance, exact edition and original operation before comparing reconciliation evidence

# Resource safety

Validate scope and current access before exposing any reconciliation metadata; Safe Rust only

# Errors

Missing, stale or mismatched reconciliation proof is explicit and cannot produce a verified outcome

# Serialization

Typed Book, independent owner and scoped reconciliation reference plus exact evidence cut

# Testing

**Proposed; NotRun.** Lost reply recovers original without second labor record
