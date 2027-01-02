<!-- Accounting balance queries contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the `ledger_book/balance_queries` Accounting contract for the Ledger Services or authorized journal reader. Planned source: `rust/crates/domains/accounting/src/ledger_book/balance_queries.rs`, listed in the pinned Accounting design. This source is not implemented at the pinned commit.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities; no external dispatch, physical control, or financial effect.

# Invariants

Read opening, activity and closing over compatible scope and actual cut; don't use default zero. Group qualification: Core validates and adapters commit; legacy statuses are not receipts.

# Integration

~~~text
versioned Accounting candidate and explicit owner effects
   ↓
Accounting balance queries contract
   ↓
Ledger Services or authorized journal reader
~~~

# Scalability

No semantic limit is imposed on eligible scoped `ledger_book` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry JournalIntent, OriginalOperation, ExpectedCut, CommittedReceipt with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

**Proposed; NotRun.** ACC102-04 (NotRun). Given: Ledger append commits but Accounting metadata persistence fails after response loss. Expected: Resolve original operation and verify exact durable receipt; repair metadata without a second journal or inferred rollback. Separate synthetic fixture: For balance queries, compare a qualified closed snapshot to the same amounts from a later edition containing pending evidence. The earlier edition cannot acquire later evidence or label it an actual.

## As built, 2027-01-02

Built in `ledger_book/balance_queries.rs`. Tested by `no_opening_means_no_closing`.
