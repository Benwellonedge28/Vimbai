# Ownership

This file owns the access violation signal contract for Alerts `security_binding`. The planned target `src/security_binding/access_violation_signal.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at source line 1543.

Exact owning design pin: [rust/crates/platform/alerts/ALERTS-DESIGN.md:1543](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/alerts/ALERTS-DESIGN.md#L1543).

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Risk flags and simulation are observations, not findings or instructions; evidence retains privacy scope. Confirmed status requires independent owner result, and import must preserve identities. For access violation signal, record the compliance binding fact with effective scope and source edition. A request or transport result cannot advance independent business state.

**File-specific invariant:** Access-violation signal remains opaque owner-reported evidence, not a new access assessment or completed incident observation. Invalid/missing source qualification keeps candidate unqualified.

# Integration

```text
approved rule and allowed evidence projection
   ↓
access violation signal
   ↓
review, policy owners and authorized metrics
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible access violation signal work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceUnqualified`, `DisclosureDenied`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `tag_kind`, `evidence_ref`, `report_revision`, `simulation_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [A05](../../ALERTS-ACCEPTANCE-169.md#a05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Toy source report S2 has no result while existing S1 observed. Present S2 unqualified and never include raw identity or protected record details.

Original acceptance trace: `rust/crates/platform/alerts/ALERTS-ACCEPTANCE-169.md#a05`. This is design qualification only; execution and owner acceptance remain NotRun.
