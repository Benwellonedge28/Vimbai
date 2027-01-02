# Ownership

This file owns the planned `src/ageing/due_dates.rs` responsibility in the [Accounting design](../../ACCOUNTING-DESIGN.md). Resolve approved terms or a contractually accepted amendment; leave legacy items without evidence undated.

The Rust file is not present at the pinned baseline. [Current aged_payables.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/src/aged_payables.rs): The route requests up to 5,000 bill and disbursement records each and uses the newest readable bill or payment date when no cutoff was supplied.

Exact planned location: [pinned master](../../ACCOUNTING-DESIGN.md) line 1016; design only, not implementation or execution evidence.

# Does not own

This file does not own authoritative ledger posting, receipts, exact-money primitives, domain evidence origination, policy publication, external payments, or user authorization.

# Invariants

Resolve approved terms or a contractually accepted amendment; leave legacy items without evidence undated. Inputs carry the relevant `ItemId, DueDate, AsOf, BucketPolicyRevision, Money` in an authorized Book scope. Evaluate scope and the exact source revision before changing local workflow state. Expose qualified output and unresolved evidence separately. Preserve existing route and source IDs through cutover.

Reconciliation rule: An amended due date needs its own accepted evidence; no evidence leaves unknown rather than today. Future child design only; existing flat source remains sole active root until separately reviewed atomic compatibility migration.

# Integration

```text
Trade open-item feed
   ↓
Accounting ageing/due_dates
   ↓
AgeingView
```

For a posting path, prepare or recover the original Ledger Services effect. Read-only paths never submit effects.

# Scalability

No semantic limit is imposed on in-scope history. Stream or page on a stable evidence cut using configurable resource budgets; a partial or truncated population is never complete.

# Determinism

Use supplied cutoff and policy revision with stable scoped identities for ordering and replay. Reject alias collisions and ambiguous evidence instead of resolving them by input order.

# Resource safety

Use safe Rust, bounded per-page state and resumable cursors. Preserve durable checkpoints and reconcile ambiguous submit results by original identity before any retry.

# Errors

Distinguish: Unqualified due date or inconsistent cutoff. Reject invalid or unauthorized inputs before side effects; classify missing evidence as pending rather than false or zero. Do not report an unknown commit as rejected.

# Serialization

Version the applicable `ItemId, DueDate, AsOf, BucketPolicyRevision, Money` envelope; use Common exact-money encoding and explicit currency on every amount. Preserve absent, unknown and zero separately and maintain existing wire keys until an approved compatibility migration.

# Testing

File-specific proposed acceptance (NotRun): A has due D and candidate D+5 without accepted evidence; retain D and keep B's absent date unknown.

Run [ACC105-01](../../ACCOUNTING-EVIDENCE-ACCEPTANCE-105.md#acc105-01) plus a module-specific test for the following rule: Resolve approved terms or a contractually accepted amendment; leave legacy items without evidence undated. Assert the affected records and evidence links, not just totals. New behavior remains NotRun.


## Canonical ageing read-side reconciliation (NotRun)

Pinned owner design: [ACCOUNTING-DESIGN.md](../../ACCOUNTING-DESIGN.md) line 1016. The former receivables-specific label is retained below as historical requirement wording only; the shared canonical planned module is src/ageing/due_dates.rs. No new receivables source or contract is introduced.

Preserve a versioned input date reference and source-identity separately from the reader projection. Missing is unknown, not an inferred date from a receipt or current time.

Proposed acceptance (NotRun): Create two synthetic document descriptors D1 date-ref T1 and D2 date-ref absent. Expect exact T1 for D1 and unknown for D2, and no receipt or obligation mutation.

Historical [ACC103-01 acceptance](../../ACCOUNTING-DESIGN.md) remains NotRun and refers to input observations only; does not transfer ownership of recognition, allocation or posting.

### Original scope-corrected proposed requirements (NotRun)

#### Ownership

This file owns the `receivables/due_dates` Accounting contract for the authorized collections or accounting reader. Planned source: `rust/crates/domains/accounting/src/ageing/due_dates.rs`, listed in the [pinned Accounting design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md). This source is not implemented at the pinned commit.

#### Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

#### Invariants

Resolve contractual date facts and versioned calendar; missing stays unknown.

Group qualification: Receipt observation and applied allocation are different.

#### Integration

```text
recognized receivable and verified receipt facts
   ↓
rust/crates/domains/accounting/src/ageing/due_dates.rs
   ↓
authorized collections or accounting reader
```

Logical roles: InvoiceEdition, ExactDue, AllocationRef, RecordedCut. These are contract roles, not existing signatures or data types at this pin.

#### Scalability

No semantic limit is imposed on eligible scoped `ageing` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

#### Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

#### Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

#### Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

#### Serialization

Carry InvoiceEdition, ExactDue, AllocationRef, RecordedCut with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

#### Testing

[ACC103-01 acceptance](../../ACCOUNTING-DESIGN.md) (NotRun). Cover this file’s exact invariant with qualifying and failing fixtures, checking typed result, scope/edition, and any actual owner outcome rather than a display status.

## As built, 2027-01-02

Built in `ageing/due_dates.rs`. Tested by `an_unaccepted_amendment_is_ignored`.
