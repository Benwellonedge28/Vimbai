<!-- Treasury Balance Reference For Public Finance; planned design only, no implementation claimed. -->

# Ownership

This file owns treasury balance reference for Public Finance. The pinned owner design declares `src/treasury_coordination/treasury_balance_reference.rs` at line 2146.

# Does not own

This file does not own general budget balance mutation, custody, statutory decision-making, financial recognition or ledger posting.

# Invariants

Qualify authoritative currency and point-in-time Treasury balances without false cross-currency total.

# Integration

~~~text
qualified fiscal authority or scoped fiscal evidence
   ↓
Treasury Balance Reference For Public Finance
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

**Proposed; NotRun.** Appropriations or treasury reports include USD100 and ZWL100 with no verified FX conversion. Expected: Show separate currencies. A synthetic qualified conversion is an explicit new view, not an unlabelled total.
