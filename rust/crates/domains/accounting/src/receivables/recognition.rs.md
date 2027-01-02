# Ownership

This file owns the `receivables/recognition` Accounting contract for the authorized collections or accounting reader. Planned source: `rust/crates/domains/accounting/src/receivables/recognition.rs`, listed in the [pinned Accounting design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md). This source is not implemented at the pinned commit.

Exact planned placement: [pinned master](../../ACCOUNTING-DESIGN.md) at source line 988; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

# Invariants

Require governed right to consideration, not invoice creation alone, with distinct contract asset when applicable.

Group qualification: Receipt observation and applied allocation are different.

Reconciliation rule: Invoice issuance observation and independently recorded recognized value remain distinct statuses.

# Integration

```text
recognized receivable and verified receipt facts
   ↓
rust/crates/domains/accounting/src/receivables/recognition.rs
   ↓
authorized collections or accounting reader
```

Logical roles: InvoiceEdition, ExactDue, AllocationRef, RecordedCut. These are contract roles, not existing signatures or data types at this pin.

# Scalability

No semantic limit is imposed on eligible scoped `receivables` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry InvoiceEdition, ExactDue, AllocationRef, RecordedCut with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

Historical named case `ACC103-01` (NotRun), exact verified owner master line 2101; [owner master](../../ACCOUNTING-DESIGN.md).

File-specific proposed acceptance (NotRun): Issued invoice I states 10 but recognition receipt unavailable; output invoice metadata and unknown recognized amount.

[ACC103-01 acceptance](../../ACCOUNTING-DESIGN.md) (NotRun). Cover this file’s exact invariant with qualifying and failing fixtures, checking typed result, scope/edition, and any actual owner outcome rather than a display status.



## Reconciled receivables reader context: supplemental debit evidence (NotRun)

The archived `receivables/debit_notes.rs.md` original (SHA-256 `d1e2b03c94f1693ad9fe0a603333ced7361a9b3c400dddff4e45d651a60a2cae`) proposed a standalone read-side design. This placement is not present in the pinned master. The exact owner path is the existing [receivables recognition surface](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md#L988). The separate [Payables debit notes design](../payables/debit_notes.rs.md) belongs to the opposite receivable/payable direction at pinned line 1009 and is unaffected. No new receivables debit-note module, source move or financial operation is authorized.

**Preserved archival intent:** keep a supplemental debit amount and reason as a distinct linked effect, never rewrite an issued invoice. Retain the original `InvoiceEdition`, `ExactDue`, `AllocationRef` and `RecordedCut` roles, stable scoped source references, exact currency/value, reason and evidence grade, with the original record and every prior edition unchanged. The supplemental document, owner-recognized effect, observed receipt and accepted allocation are independently identified.

**Owner boundary:** consume an opaque documentary supplemental-debit fact from [Invoicing’s debit-note fact contract](../../../invoicing/src/accounting/debit_note_fact.rs.md); receipt observation and document issuance prove neither recognized receivable increase nor applied allocation. A read-side reader displays a separately supplied Accounting recognition/result reference for the exact invoice edition and linked effect; Ledger Services owns any durable posting receipt. If the result reference is absent or refers to the wrong edition/scope, report unknown or conflicting recognized effect, not an increased recognized balance. Preserve explicit zero as zero and missing, redacted and unsupported independently. Repeated original debit-fact ID is not a second effect. No debit note issuance, invoice rewrite, legal determination, collection, authorization, ledger posting, or payment execution occurs at this surface.

**Preserved acceptance trace, NotRun:** [ACC103-01](../../ACCOUNTING-DESIGN.md) retains the original invoice and receipt and separates observed payment from accepted allocation. Its archived case line survives verbatim in the current Accounting master. Additional isolated fixture: a fictional issued invoice I/rev1 has USD 100 previously recognized; documentary supplemental note N/rev1 describes USD 5 and a reason but a separate recognition/result reference is absent. The reader retains I/rev1 USD 100 and displays N/rev1 as documentary only, with unknown recognized supplement. A supplied result referring instead to I/rev2 remains conflicting. A separate synthetic admitted USD 0 supplement remains explicit zero. Repeated N/rev1 does not add another effect. A USD 30 observed receipt without accepted allocation cannot reduce the previously recognized open amount; only independently supplied qualified result metadata permits the relevant confirmed value to be read. Test immutable source editions and no owner-state change. All implementation and acceptance execution remain NotRun.

## As built, 2027-01-02

Built in `receivables/recognition.rs`. Tested by `an_invoice_alone_is_not_a_receivable`.
