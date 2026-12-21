<!-- Reconciliation / receipt matching; planned design only, no implementation claimed. -->

# Ownership

This file owns the receipt matching contract for Integrations `reconciliation/operations`. The planned target `src/reconciliation/operations/receipt_matching.rs` appears in the [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 1448.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines. No protected effect is executed here.

# Invariants

Separate durable local staging, external transport, provider processing and owner effect. Only separately confirmed Banking, ledger or domain results may upgrade the business state. For receipt matching, record transport, receiver processing and owner effect separately, using the same scoped original operation. No independent effect can be inferred from status labels. This is a read-only interpretation of recorded adapter metadata. It starts no transport, request, callback, schedule, download, or externally applied operation.

# Integration

~~~text
qualified application request and provider/owner evidence
   ↓
Reconciliation / receipt matching
   ↓
scoped reconciliation and authorized read consumers
~~~

# Scalability

No semantic limit is imposed on eligible receipt matching work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `ConflictingReference`, `EffectUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `source_evidence_ref`, `external_reference`, `owner_effect_ref`, `outcome_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/reconciliation/operations/receipt_matching.rs, use an isolated fixture for this contract: For receipt matching, record transport, receiver processing and owner effect separately, using the same scoped original operation. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
