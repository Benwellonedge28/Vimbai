<!-- Cash Accrual Bridge evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns cash accrual bridge for Public Finance. The pinned owner design declares `src/fiscal_reconciliation/cash_accrual_bridge.rs` at line 2710.

# Does not own

This file does not own general budget balance mutation, custody, statutory decision-making, financial recognition or ledger posting.

# Invariants

Planned module; absent at the pin. PUBLIC-FINANCE-DESIGN.md line 2710 specifies src/fiscal_reconciliation/cash_accrual_bridge.rs. Required behavior: Preserve timing and recognition differences between verified Treasury cash and qualifying Accounting actual.

# Integration

~~~text
qualified fiscal authority or scoped fiscal evidence
   ↓
Cash Accrual Bridge evidence boundary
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

**Proposed; NotRun.** Payment request and bank confirmation arrive in stages after accounting recognised an obligation. Expected: Respect cash, payment and posted states independently. Request is not settlement; cash confirmation is not journal proof. At the cash accrual bridge boundary, make the original observation incomplete while retaining the prior qualified record. Verify: Required behavior: Preserve timing and recognition differences between verified Treasury cash and qualifying Accounting actual. Compare source result, not an inferred write.
