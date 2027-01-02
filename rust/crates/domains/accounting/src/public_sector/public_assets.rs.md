# Ownership

This file owns the planned `src/public_sector/public_assets.rs` responsibility in the [Accounting design](../../ACCOUNTING-DESIGN.md). Link public asset accounting to accepted control and approved measurement without inferring title or custody.

The Rust file is not present at the pinned baseline.


Exact planned placement: [pinned master](../../ACCOUNTING-DESIGN.md) at source line 1341; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own authoritative ledger posting, receipts, exact-money primitives, domain evidence origination, policy publication, external payments, or user authorization.

# Invariants

Link public asset accounting to accepted control and approved measurement without inferring title or custody. Inputs carry the relevant `FundId, AuthorityRevision, FiscalPeriod, CommitmentId, Money` in an authorized Book scope. Evaluate scope and the exact source revision before changing local workflow state. Expose qualified output and unresolved evidence separately. Preserve existing route and source IDs through cutover.

Reconciliation rule: Asset record links independently accepted control and measurement source without inferring title.

# Integration

```text
Accepted budget authority and eligible events
   ↓
Accounting public_sector/public_assets
   ↓
Budgetary evidence or approved accounting treatment
```

For a posting path, prepare or recover the original Ledger Services effect. Read-only paths never submit effects.

# Scalability

No semantic limit is imposed on in-scope history. Stream or page on a stable evidence cut using configurable resource budgets; a partial or truncated population is never complete.

# Determinism

Use supplied cutoff and policy revision with stable scoped identities for ordering and replay. Reject alias collisions and ambiguous evidence instead of resolving them by input order.

# Resource safety

Use safe Rust, bounded per-page state and resumable cursors. Preserve durable checkpoints and reconcile ambiguous submit results by original identity before any retry.

# Errors

Distinguish: Uncovered authority or unreconciled financial / budget cut. Reject invalid or unauthorized inputs before side effects; classify missing evidence as pending rather than false or zero. Do not report an unknown commit as rejected.

# Serialization

Version the applicable `FundId, AuthorityRevision, FiscalPeriod, CommitmentId, Money` envelope; use Common exact-money encoding and explicit currency on every amount. Preserve absent, unknown and zero separately and maintain existing wire keys until an approved compatibility migration.

# Testing

File-specific acceptance (NotRun): A synthetic asset A has valuation record but no ownership evidence; preserve valuation and leave title unknown.

Run [ACC105-08](../../ACCOUNTING-EVIDENCE-ACCEPTANCE-105.md#acc105-08) plus a module-specific test for the following rule: Link public asset accounting to accepted control and approved measurement without inferring title or custody. Assert the affected records and evidence links, not just totals. New behavior remains NotRun.


## Reconciled prior alias requirements (design only; NotRun)

<!-- Public Sector Public Assets evidence cut; planned design only, no implementation claimed. -->

## Ownership

This file owns the `public_sector/public_assets` Accounting contract for the fund and public accounting reader. Planned source: `rust/crates/domains/accounting/src/public_sector/public_assets.rs`, listed in the [pinned Accounting design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md). This source is not implemented at the pinned commit. The pinned owner design declares `src/public_sector/public_assets.rs` at line 1341.

## Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

## Invariants

Use Assets evidence and Accounting policy, with separate custody and valuation observations. Group qualification: Restricted, approved, received and posted need distinct proof.

## Integration

~~~text
fund owner restrictions and observed movements
   ↓
Public Sector Public Assets evidence cut
   ↓
fund and public accounting reader
~~~

## Scalability

No semantic limit is imposed on eligible scoped `public_sector` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

## Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

## Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

## Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

## Serialization

Carry FundId, RestrictionEdition, ExactPosition, DurableEffect with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

## Testing

**Proposed; NotRun.** A1 and similarly labelled A2 keep distinct original identities; no physical readiness follows from either record.

## As built, 2027-01-02

Built in `public_sector/public_assets.rs`. Tested by `a_valuation_is_not_title`.
