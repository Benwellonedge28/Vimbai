# Ownership

This file owns the planned `src/extensions/mod.rs` responsibility in the [Accounting design](../../ACCOUNTING-DESIGN.md). Expose approved provider ports without introducing arbitrary executable plugins or bypassing Accounting review.

The Rust file is not present at the pinned baseline.


Exact planned placement: [pinned master](../../ACCOUNTING-DESIGN.md) at source line 1623; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own authoritative ledger posting, receipts, exact-money primitives, domain evidence origination, policy publication, external payments, or user authorization.

# Invariants

Expose approved provider ports without introducing arbitrary executable plugins or bypassing Accounting review. Inputs carry the relevant `ProviderId, ProviderRevision, Purpose, CapabilitySet, DecisionRef` in an authorized Book scope. Evaluate scope and the exact source revision before changing local workflow state. Expose qualified output and unresolved evidence separately. Preserve existing route and source IDs through cutover.

Reconciliation rule: Provider registry selection pins the exact capability set and version chosen for a reporting purpose without treating a schema-compatible provider as eligible. Explicit child contracts: `accounting_rule.rs`, `accounting_treatment.rs`, `capability_negotiation.rs`, `compatibility.rs`, `framework_provider.rs`, `registry.rs`, `report_definition.rs`, `validation.rs`.

# Integration

```text
Approved framework or report provider
   ↓
Accounting extensions/mod
   ↓
Validated Accounting rule decision
```

For a posting path, prepare or recover the original Ledger Services effect. Read-only paths never submit effects.

# Scalability

No semantic limit is imposed on in-scope history. Stream or page on a stable evidence cut using configurable resource budgets; a partial or truncated population is never complete.

# Determinism

Use supplied cutoff and policy revision with stable scoped identities for ordering and replay. Reject alias collisions and ambiguous evidence instead of resolving them by input order.

# Resource safety

Use safe Rust, bounded per-page state and resumable cursors. Preserve durable checkpoints and reconcile ambiguous submit results by original identity before any retry.

# Errors

Distinguish: Unsupported capability, incompatible schema or conflicting active provider. Reject invalid or unauthorized inputs before side effects; classify missing evidence as pending rather than false or zero. Do not report an unknown commit as rejected.

# Serialization

Version the applicable `ProviderId, ProviderRevision, Purpose, CapabilitySet, DecisionRef` envelope; use Common exact-money encoding and explicit currency on every amount. Preserve absent, unknown and zero separately and maintain existing wire keys until an approved compatibility migration.

# Testing

File-specific acceptance (NotRun): Mock provider P1 carries report disclosure capability at R1; provider P2 decodes schema but lacks that capability. The view identifies P1 only as eligible and records P2 unsupported.

Run [ACC105-03](../../ACCOUNTING-EVIDENCE-ACCEPTANCE-105.md#acc105-03) plus a module-specific test for the following rule: Expose approved provider ports without introducing arbitrary executable plugins or bypassing Accounting review. Assert the affected records and evidence links, not just totals. New behavior remains NotRun.

## As built, 2027-01-02

Built in `extensions.rs`.
