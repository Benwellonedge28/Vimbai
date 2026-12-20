<!-- Maintenance total cost of ownership reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns total cost of ownership reference in the Maintenance `maintenance_economics` namespace. It is the implementation contract for planned `src/maintenance_economics/total_cost_of_ownership_reference.rs` at repository pin `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`, not a runtime capability.

# Does not own

This file does not own valuation, budget approval, tax, settlement or ledger posting. It does not change the baseline adapter, consumer or stored records; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Preserve inclusion/exclusion and scenario basis; avoid double-counting component amounts already in aggregate results. Scope every result to authorized tenant, Book and equipment where applicable; preserve the distinction between observed, proposed and qualified owner evidence.

# Integration

~~~text
qualified Costing, Budgeting, Finance or Assets evidence
   ↓
Maintenance total cost of ownership reference contract
   ↓
maintenance cost projection reader
~~~

# Scalability

No semantic limit is imposed on valid records. Use seek pagination or a bounded per-call batch budget; continuation stays on the same authorized snapshot and does not convert partial results to complete ones.

# Determinism

Pin editions and the as-of cutoff explicitly; canonicalize by scenario revision, currency, period and source evidence ID rather than arrival order. Conflicting versions require explicit selection or rejection.

# Resource safety

Use safe Rust, checked arithmetic and caller-driven budgets; do not hold a store lock across external calls. Redact or omit unrelated evidence before crossing scopes. Cancellation after dispatch leaves an unresolved outcome until reconciled.

# Errors

Report malformed input, inaccessible evidence, incompatible version or units, stale evidence and incomplete coverage distinctly. Omit unqualified result values without fabricating zero, normal condition or success.

# Serialization

Use a versioned representation carrying work and scenario revisions, exact Common money/currency, basis period and owner-result reference. Retain source identifiers and units without lossy coercion. Unknown schema majors fail closed; preserve prior published shapes via versioned adapters.

# Testing

**Proposed; NotRun.** **Estimate, actual and aggregate.** Given USD 120 projected, a USD 60 approved charge, a cost line receipt and no qualified refreshed job total, show estimate and line separately and aggregate outcome unresolved. For a USD 100 budget line with no actuals coverage, do not display USD 100 available or spend of zero. Internally different currencies require separate buckets or explicit owner conversion evidence. Verify the total cost of ownership reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
