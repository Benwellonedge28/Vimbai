# Ownership

This file owns the confidence binding contract for Alerts `intelligence_binding`. The planned target `src/intelligence_binding/confidence_binding.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at source line 1505.


Exact planned placement: [pinned master](../../ALERTS-DESIGN.md) at source line 1505; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Risk flags and simulation are observations, not findings or instructions; evidence retains privacy scope. Confirmed status requires independent owner result, and import must preserve identities. For confidence binding, record the intelligence binding fact with effective scope and source edition. A request or transport result cannot advance independent business state.

Reconciliation rule: Confidence values require an identified estimation edition and may be absent; a supplied zero differs from missing.

# Integration

```text
approved rule and allowed evidence projection
   ↓
confidence binding
   ↓
review, policy owners and authorized metrics
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible confidence binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceUnqualified`, `DisclosureDenied`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `tag_kind`, `evidence_ref`, `report_revision`, `simulation_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): Display confidence zero for estimate E1 and unknown for E2 with no value, and do not label either confirmed.

Apply [A05](../../ALERTS-ACCEPTANCE-169.md#a05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
