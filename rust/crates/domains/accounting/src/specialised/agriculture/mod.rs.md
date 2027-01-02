# Ownership

This file owns the planned `src/specialised/agriculture/mod.rs` responsibility in the [Accounting design](../../../ACCOUNTING-DESIGN.md). Route agriculture policy only under an approved framework edition and accepted operational evidence.

The Rust file is not present at the pinned baseline.


Exact planned placement: [pinned master](../../../ACCOUNTING-DESIGN.md) at source line 1425; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own authoritative ledger posting, receipts, exact-money primitives, domain evidence origination, policy publication, external payments, or user authorization.

# Invariants

Route agriculture policy only under an approved framework edition and accepted operational evidence. Inputs carry the relevant `FrameworkEdition, ApplicabilityDecision, SourceId, MeasurementRevision, Money` in an authorized Book scope. Evaluate scope and the exact source revision before changing local workflow state. Expose qualified output and unresolved evidence separately. Preserve existing route and source IDs through cutover.

Reconciliation rule: Agricultural operational evidence and framework applicability decision stay separately typed in specialised record views. Explicit child contracts: `agricultural_produce.rs`, `biological_assets.rs`.

# Integration

```text
Qualified specialised domain evidence
   ↓
Accounting specialised/agriculture/mod
   ↓
Approved accounting measurement or note
```

For a posting path, prepare or recover the original Ledger Services effect. Read-only paths never submit effects.

# Scalability

No semantic limit is imposed on in-scope history. Stream or page on a stable evidence cut using configurable resource budgets; a partial or truncated population is never complete.

# Determinism

Use supplied cutoff and policy revision with stable scoped identities for ordering and replay. Reject alias collisions and ambiguous evidence instead of resolving them by input order.

# Resource safety

Use safe Rust, bounded per-page state and resumable cursors. Preserve durable checkpoints and reconcile ambiguous submit results by original identity before any retry.

# Errors

Distinguish: Unavailable framework edition or source evidence; inconsistent measurement. Reject invalid or unauthorized inputs before side effects; classify missing evidence as pending rather than false or zero. Do not report an unknown commit as rejected.

# Serialization

Version the applicable `FrameworkEdition, ApplicabilityDecision, SourceId, MeasurementRevision, Money` envelope; use Common exact-money encoding and explicit currency on every amount. Preserve absent, unknown and zero separately and maintain existing wire keys until an approved compatibility migration.

# Testing

File-specific acceptance (NotRun): Mock harvest observation H1 with measurement M1 but applicability decision absent; specialised view keeps H1 unresolved and displays no recognized measurement.

Run [ACC105-11](../../../ACCOUNTING-EVIDENCE-ACCEPTANCE-105.md#acc105-11) plus a module-specific test for the following rule: Route agriculture policy only under an approved framework edition and accepted operational evidence. Assert the affected records and evidence links, not just totals. New behavior remains NotRun.

## As built, 2027-01-02

Built in `specialised/agriculture.rs`. Tested by `a_harvest_without_a_decision_stays_unresolved`.
