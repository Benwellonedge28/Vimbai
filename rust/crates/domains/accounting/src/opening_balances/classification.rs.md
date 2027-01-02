<!-- Accounting classification contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the `opening_balances/classification` Accounting contract for the opening-position owner and Ledger Services. Planned source: `rust/crates/domains/accounting/src/opening_balances/classification.rs`, listed in the pinned Accounting design. This source is not implemented at the pinned commit.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities; no external dispatch, physical control, or financial effect.

# Invariants

Keep retained earnings, liabilities, inventory, assets and suspense as distinct approved treatment, not inferred from signs alone. Group qualification: Unchanged totals do not verify mappings or justify cutover.

# Integration

~~~text
authorized historical source and approved exact account mappings
   ↓
Accounting classification contract
   ↓
opening-position owner and Ledger Services
~~~

# Scalability

No semantic limit is imposed on eligible scoped `opening_balances` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry SourceCut, AccountMap, Position, EffectReference with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

**Proposed; NotRun.** ACC102-05 (NotRun). Given: Opening debits and credits both total USD 500. A supplier balance was mapped to the wrong stable account ID. Expected: Block cutover despite exact totals. Preserve staged prior states and require verified source mapping and independent readback. Separate synthetic fixture: Reuse the display label of classification on a different exact identifier in a second owner namespace. The qualified first identifier stays distinct and the second cannot inherit its classification, relationship or authority.

## As built, 2027-01-02

Built in `opening_balances/classification.rs`. Tested by `a_credit_is_not_automatically_a_liability`.
