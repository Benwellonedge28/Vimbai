<!-- Accounting accounting treatment contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/extensions/accounting_treatment.rs` responsibility in the Accounting design. Map approved provider result to accounting-owned intent semantics without giving the provider write access to journals. The Rust file is not present at the pinned baseline.

# Does not own

This file does not own authoritative ledger posting, receipts, exact-money primitives, domain evidence origination, policy publication, external payments, or user authorization; no external dispatch, physical control, or financial effect.

# Invariants

Map approved provider result to accounting-owned intent semantics without giving the provider write access to journals. Inputs carry the relevant `ProviderId, ProviderRevision, Purpose, CapabilitySet, DecisionRef` in an authorized Book scope. Evaluate scope and the exact source revision before changing local workflow state. Expose qualified output and unresolved evidence separately. Preserve existing route and source IDs through cutover.

# Integration

~~~text
Approved framework or report provider
   ↓
Accounting accounting treatment contract
   ↓
Validated Accounting rule decision
~~~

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

**Proposed; NotRun.** **Extensions / NotRun.** A provider missing the required disclosure capability is not activated for that purpose even if its schema can be decoded. Prior qualified providers remain unaffected. Separate synthetic fixture: Keep the numeric values equal but substitute the scoped accounting treatment evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.

## As built, 2027-01-02

Built in `extensions/accounting_treatment.rs`. Tested by `a_provider_result_becomes_accounting_meaning`.
