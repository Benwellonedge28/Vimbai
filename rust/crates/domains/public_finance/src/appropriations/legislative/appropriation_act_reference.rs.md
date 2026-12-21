<!-- Appropriation Act Reference evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns appropriation act reference for Public Finance. The pinned owner design declares `src/appropriations/legislative/appropriation_act_reference.rs` at line 1073.

# Does not own

This file does not own general budget balance mutation, custody, statutory decision-making, financial recognition or ledger posting.

# Invariants

Planned module; absent at the pin. PUBLIC-FINANCE-DESIGN.md line 1073 specifies src/appropriations/legislative/appropriation_act_reference.rs. Required behavior: Verify enactment reference and active applicability at claimed scope, not an unapproved draft text.

# Integration

~~~text
qualified fiscal authority or scoped fiscal evidence
   ↓
Appropriation Act Reference evidence boundary
   ↓
authorised budget, Treasury or fiscal reporting consumer
~~~

# Scalability

No semantic limit is imposed on qualified fiscal periods, budget lines or commitments. Page by stable scope and enforce explicit memory and work budgets.

# Determinism

Freeze scope, fiscal cut, versions, owner evidence and stable ordering. Use exact amounts and versioned rounding or conversion policy.

# Resource safety

Safe Rust only. Use checked resources and bounded pages. Cancellation must preserve prior authoritative effects and their receipts.

# Errors

Distinguish validation, unauthorized scope, conflict, insufficient capacity, unsupported and unknown outcome. Do not expose protected details or infer success from missing evidence.

# Serialization

Version persisted or exchanged evidence. Bind scope, currency, fiscal period, revision and original operation reference. Do not serialize credentials; transient state has no independent wire format.

# Testing

**Proposed; NotRun.** A proposed spending plan and a separate approved appropriation for the same programme are available. Expected: Only qualified approval creates statutory authority. A planning record and approval receipt never imply cash or ledger posting. At the appropriation act reference boundary, make the original observation incomplete while retaining the prior qualified record. Verify: Required behavior: Verify enactment reference and active applicability at claimed scope, not an unapproved draft text. Compare source result, not an inferred write.
