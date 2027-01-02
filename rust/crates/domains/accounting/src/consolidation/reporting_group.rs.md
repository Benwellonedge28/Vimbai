<!-- Consolidation Reporting Group evidence cut; planned design only, no implementation claimed. -->

# Ownership

This file owns the `consolidation/reporting_group` Accounting contract for the authorized group-report builder. Planned source: `rust/crates/domains/accounting/src/consolidation/reporting_group.rs`, listed in the [pinned Accounting design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md). This source is not implemented at the pinned commit. The pinned owner design declares `src/consolidation/reporting_group.rs` at line 1356.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

# Invariants

Bind group identity, exact members and versioned ownership/control decision. Group qualification: A consolidated view cannot write member books.

# Integration

~~~text
separately qualified member facts and group policy
   ↓
Consolidation Reporting Group evidence cut
   ↓
authorized group-report builder
~~~

# Scalability

No semantic limit is imposed on eligible scoped `consolidation` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry GroupEdition, MemberCut, CurrentControl, GroupAdjustment with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

**Proposed; NotRun.** Two Books show USD40 and EUR40 at one observed scope; keep currency values separate and mark comparability incomplete without a common basis.

## As built, 2027-01-02

Built in `consolidation/reporting_group.rs`. Tested by `a_group_needs_its_decision`.
