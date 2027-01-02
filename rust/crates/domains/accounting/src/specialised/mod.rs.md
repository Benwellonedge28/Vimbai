# Ownership

This file owns the planned `src/specialised/mod.rs` responsibility in the [Accounting design](../../ACCOUNTING-DESIGN.md). Expose specialised Accounting policies only when approved framework edition and source evidence qualify; disable unsupported families explicitly.

The Rust file is not present at the pinned baseline.


Exact planned placement: [pinned master](../../ACCOUNTING-DESIGN.md) at source line 1393; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own authoritative ledger posting, receipts, exact-money primitives, domain evidence origination, policy publication, external payments, or user authorization.

# Invariants

Expose specialised Accounting policies only when approved framework edition and source evidence qualify; disable unsupported families explicitly. Inputs carry the relevant `FrameworkEdition, ApplicabilityDecision, SourceId, MeasurementRevision, Money` in an authorized Book scope. Evaluate scope and the exact source revision before changing local workflow state. Expose qualified output and unresolved evidence separately. Preserve existing route and source IDs through cutover.

Reconciliation rule: Specialised family availability is independently evidenced for the requested framework edition and source record, not inherited from support for another family. Explicit child contracts: `agriculture/mod.rs`, `borrowing_costs/mod.rs`, `employee_benefits/mod.rs`, `financial_instruments/mod.rs`, `hyperinflation/mod.rs`, `leases/mod.rs`, `provisions/mod.rs`.

# Integration

```text
Qualified specialised domain evidence
   ↓
Accounting specialised/mod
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

File-specific acceptance (NotRun): Fixture Book B1 has a qualified lease source and configured lease family, but agriculture family lacks applicable framework decision. Report shows qualified lease evidence separately and agriculture unsupported or pending.

Run [ACC105-11](../../ACCOUNTING-EVIDENCE-ACCEPTANCE-105.md#acc105-11) plus a module-specific test for the following rule: Expose specialised Accounting policies only when approved framework edition and source evidence qualify; disable unsupported families explicitly. Assert the affected records and evidence links, not just totals. New behavior remains NotRun.

## As built, 2027-01-02

Built in `specialised.rs`. Tested by `a_family_without_a_framework_decision_waits`.
