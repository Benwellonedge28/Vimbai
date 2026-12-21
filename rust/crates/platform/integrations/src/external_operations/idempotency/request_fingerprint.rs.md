# Ownership

This file owns the request fingerprint contract for Integrations `external_operations/idempotency`. The planned target `src/external_operations/idempotency/request_fingerprint.rs` appears in the [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 1366.

Exact planned location: [pinned master](../../../INTEGRATIONS-DESIGN.md) line 1366; design only, not implementation or execution evidence.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Separate durable local staging, external transport, provider processing and owner effect. Only separately confirmed Banking, ledger or domain results may upgrade the business state. For request fingerprint, record the external operations / idempotency fact with effective scope and source edition. A request or transport result cannot advance independent business state.

Reconciliation rule: Opaque recorded request fingerprints identify the observed request revision only, never execution success.

# Integration

```text
qualified application request and provider/owner evidence
   ↓
request fingerprint
   ↓
scoped reconciliation and authorized read consumers
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible request fingerprint work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `ConflictingReference`, `EffectUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `source_evidence_ref`, `external_reference`, `owner_effect_ref`, `outcome_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A request record at revision 1 and correction at revision 2 retain separate recorded fingerprint references.

Apply [I03](../../../INTEGRATIONS-ACCEPTANCE-169.md#i03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
