# Ownership

This file owns stale observation for Risk.

Exact planned placement: [pinned master](../../RISK-DESIGN.md) at source line 1096; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own holdings custody, pure numerical methods, security authorization, independent audit or general-ledger posting.

# Invariants

Planned module; absent at the pin. RISK-DESIGN.md line 1096 specifies src/offline/stale_observation.rs.

Required behavior: Preserve data age and applicability, with pending verification rather than promoting cache to current evidence.

Reconciliation rule: An offline observation descriptor retains original recorded timestamp and source revision, with its separately declared freshness status preserved.

# Integration

```text
qualified scope, exposure and model inputs
   ↓
stale observation for Risk
   ↓
authorised risk, governance or reporting consumer
```

# Scalability

No semantic limit is imposed on qualified positions, transactions, observations or retained assessments. Page by stable scope and enforce explicit memory and work budgets.

# Determinism

Freeze scope, valuation cut, versions, owner evidence and stable ordering. Use exact amounts and versioned rounding or conversion policy.

# Resource safety

Safe Rust only. Use checked resources and bounded pages. Cancellation must preserve prior authoritative effects and their receipts.

# Errors

Distinguish validation, unauthorized scope, conflict, insufficient capacity, unsupported and unknown outcome. Do not expose protected details or infer success from missing evidence.

# Serialization

Version persisted or exchanged evidence. Bind scope, currency, applicable horizon, revision and original operation reference. Do not serialize credentials; transient state has no independent wire format.

# Testing

Historical case `IR71-03` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1556; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Toy offline report observation O1 source edition 1 has supplied Stale label; read O1 edition 1 and Stale without substituting any current data.

IR71-03 (NotRun): A stale positive quote, explicit zero and missing observation exist at different cuts. Expected: The three remain distinct states. Stale quote is only usable under explicit labelled policy; no silently invented value.


---



### Revision 71: Stale Observation For Risk

**Planned; NotRun.** `src/offline/stale_observation.rs` is absent from `2187ba166dcc`; see [RISK-DESIGN.md](../../RISK-DESIGN.md), pinned blob `05c3cf5d3160e31f78660d9d6f374fd0dbe8f55d`, line 1096.

Preserve data age and applicability, with pending verification rather than promoting cache to current evidence.

Acceptance: IR71-03 (NotRun): A stale positive quote, explicit zero and missing observation exist at different cuts. Expected: The three remain distinct states. Stale quote is only usable under explicit labelled policy; no silently invented value.
