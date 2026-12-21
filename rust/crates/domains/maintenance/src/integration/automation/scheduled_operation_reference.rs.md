<!-- Maintenance scheduled operation reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns scheduled operation reference in the Maintenance `integration/automation` namespace. It is the implementation contract for planned `src/integration/automation/scheduled_operation_reference.rs` at repository pin `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`, not a runtime capability.

# Does not own

This file does not own the downstream domain’s mutable state or confirmation of its business effects. It does not change the baseline adapter, consumer or stored records; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Track definitive scheduler occurrence/run ID; a run record is not proof a maintenance target performed a transition. Scope every result to authorized tenant, Book and equipment where applicable; preserve the distinction between observed, proposed and qualified owner evidence.

# Integration

~~~text
qualified Automation evidence or scoped Maintenance request
   ↓
Maintenance scheduled operation reference contract
   ↓
Automation public port or authorized Maintenance reader
~~~

# Scalability

No semantic limit is imposed on valid records. Use seek pagination or a bounded per-call batch budget; continuation stays on the same authorized snapshot and does not convert partial results to complete ones.

# Determinism

Pin editions and the as-of cutoff explicitly; canonicalize by operation ID plus confirmed source revision rather than arrival order. Conflicting versions require explicit selection or rejection.

# Resource safety

Use safe Rust, checked arithmetic and caller-driven budgets; do not hold a store lock across external calls. Redact or omit unrelated evidence before crossing scopes. Cancellation after dispatch leaves an unresolved outcome until reconciled.

# Errors

Report InvalidInput, ScopeDenied, UnsupportedVersion, OwnerDeclined or OutcomeUnknown distinctly. For a lost reply, query or reconcile the original scoped operation before any retry. Do not infer rejection from a timeout.

# Serialization

Use a versioned representation carrying port and schema version, tenant/Book, operation ID, evidence kind, source revision and qualified outcome, Automation record ID and effective edition where supplied. Retain source identifiers and units without lossy coercion. Unknown schema majors fail closed; preserve prior published shapes via versioned adapters.

# Testing

**Proposed; NotRun.** **Lost downstream reply and wrong evidence.** Dispatch one permitted operation with a frozen scope and simulate a lost reply following independently durable receipt. Recover through lookup using original operation ID, with no second business effect. Reject cross-Book or changed-payload receipts and distinguish accepted intake, owner outcome and posted financial evidence. Run the same envelope tests against every integration namespace without implying a backend passed. Verify the scheduled operation reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
