# Ownership

This file owns the planned `src/ageing/calculation.rs` responsibility in the [Accounting design](../../ACCOUNTING-DESIGN.md). Calculate days past due from explicit cutoff and due date on the configured calendar, not the run timestamp.

The Rust file is not present at the pinned baseline. [Current aged_payables.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/src/aged_payables.rs): The route requests up to 5,000 bill and disbursement records each and uses the newest readable bill or payment date when no cutoff was supplied.

Exact planned location: [pinned master](../../ACCOUNTING-DESIGN.md) line 1017; design only, not implementation or execution evidence.

# Does not own

This file does not own authoritative ledger posting, receipts, exact-money primitives, domain evidence origination, policy publication, external payments, or user authorization.

# Invariants

Calculate days past due from explicit cutoff and due date on the configured calendar, not the run timestamp. Inputs carry the relevant `ItemId, DueDate, AsOf, BucketPolicyRevision, Money` in an authorized Book scope. Evaluate scope and the exact source revision before changing local workflow state. Expose qualified output and unresolved evidence separately. Preserve existing route and source IDs through cutover.

Reconciliation rule: Age is computed against explicit cut date on recorded calendar edition, independent of execution date. Future child design only; existing flat source remains sole active root until separately reviewed atomic compatibility migration.

# Integration

```text
Trade open-item feed
   ↓
Accounting ageing/calculation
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

File-specific proposed acceptance (NotRun): Same due D and cutoff D+2 on separate run days retain age 2.

Run [ACC105-01](../../ACCOUNTING-EVIDENCE-ACCEPTANCE-105.md#acc105-01) plus a module-specific test for the following rule: Calculate days past due from explicit cutoff and due date on the configured calendar, not the run timestamp. Assert the affected records and evidence links, not just totals. New behavior remains NotRun.


## Candidate 123: original-path canonical reconciliation (design-only; NotRun)

Pinned master `rust/crates/domains/accounting/ACCOUNTING-DESIGN.md` line 1017 declares `src/ageing/calculation.rs`, not the archived path `src/receivables/calculation.rs`. The current companion remains the sole ageing implementation contract. The original archived proposal below is retained solely as historical source-input semantics; receivables remains the upstream owner of its open-item facts and Accounting is the owner of treatment. No duplicate planned source is created.

Ageing calculation owns elapsed time from explicit due date, as-of cut and supplied calendar/ageing policy. Its monetary input is the qualified read projection of open residuals; the archived opening/adjustment/receipt arithmetic is an upstream receivables requirement, not reimplemented as ageing logic. Preserve supplied applied versus queued receipt labels separately and never treat the request timestamp as the cutoff.

Proposed acceptance (NotRun): Two synthetic views share due date D and cut D+2; one source view has additional queued but unapplied receipt and other does not. Age stays two date units, both original qualified residual inputs remain separate and queued receipt does not reduce committed ageing values.

Named original case: ACC103-01 (NotRun), preserve unallocated receipt distinction.

### Ownership

This file owns the `receivables/calculation` Accounting contract for the authorized collections or accounting reader. Planned source: `rust/crates/domains/accounting/src/receivables/calculation.rs`, listed in the [pinned Accounting design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md). This source is not implemented at the pinned commit.

### Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

### Invariants

Compute opening plus recognized adjustments less independently applied receipts, not planned or queued payments.

Group qualification: Receipt observation and applied allocation are different.

### Integration

```text
recognized receivable and verified receipt facts
   ↓
rust/crates/domains/accounting/src/receivables/calculation.rs
   ↓
authorized collections or accounting reader
```

Logical roles: InvoiceEdition, ExactDue, AllocationRef, RecordedCut. These are contract roles, not existing signatures or data types at this pin.

### Scalability

No semantic limit is imposed on eligible scoped `receivables` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

### Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

### Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

### Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

### Serialization

Carry InvoiceEdition, ExactDue, AllocationRef, RecordedCut with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

### Testing

[ACC103-01 acceptance](../../ACCOUNTING-DESIGN.md) (NotRun). Cover this file’s exact invariant with qualifying and failing fixtures, checking typed result, scope/edition, and any actual owner outcome rather than a display status.

## As built, 2027-01-02

Built in `ageing/calculation.rs`. Tested by `age_depends_only_on_the_cutoff`.
