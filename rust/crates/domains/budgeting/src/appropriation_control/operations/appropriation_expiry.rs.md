<!-- Budgeting appropriation expiry contract; planned design only, no implementation claimed. -->

# Ownership

This file owns appropriation expiry for Budgeting.

# Does not own

This file does not own statutory authority, security permission, cash, accounting recognition or ledger posting; no operational execution, authorization or funds movement.

# Invariants

End new spend at cut with history intact; only explicitly authorized follow-on releases remain eligible.

# Integration

~~~text
authorised budget requester and externally qualified owner evidence
   ↓
Budgeting appropriation expiry contract
   ↓
authorised budget-control or reporting consumer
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

**Proposed; NotRun.** PF70-07 (NotRun): End-of-year balances show unused authority without signed carry-forward. Expected: Close against historic period; no automatic next-year allowance. Approved carry-forward links two years without rewriting either. Assert the appropriation expiry evidence has the exact owner revision and cut; unrelated owner state remains unchanged.
