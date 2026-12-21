<!-- Guarantee Call Reference evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns guarantee call reference for Public Finance. The pinned owner design declares `src/guarantees/guarantee_call_reference.rs` at line 2210.

# Does not own

This file does not own general budget balance mutation, custody, statutory decision-making, financial recognition or ledger posting.

# Invariants

Planned module; absent at the pin. PUBLIC-FINANCE-DESIGN.md line 2210 specifies src/guarantees/guarantee_call_reference.rs. Required behavior: Require independent qualified call evidence and liability assessment, not automatic payment.

# Integration

~~~text
qualified fiscal authority or scoped fiscal evidence
   ↓
Guarantee Call Reference evidence boundary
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

**Proposed; NotRun.** A borrowing ceiling, signed facility, verified draw and guarantee call occur independently. Expected: Separate available legal authority, debt exposure, received cash and guarantee liability assessment. No automatic debt or posting from approval. At the guarantee call reference boundary, make the original observation incomplete while retaining the prior qualified record. Verify: Required behavior: Require independent qualified call evidence and liability assessment, not automatic payment. Compare source result, not an inferred write.
