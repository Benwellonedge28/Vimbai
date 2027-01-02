<!-- Accounting reporting date alignment; planned design only, no implementation claimed. -->

# Ownership

This file owns the `consolidation/reporting_date_alignment` Accounting contract for the authorized group-report builder. Planned source: `rust/crates/domains/accounting/src/consolidation/reporting_date_alignment.rs`, listed in the pinned Accounting design. This source is not implemented at the pinned commit.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities; no payment, external filing, authority change, or journal execution.

# Invariants

Report incompatible dates/recording cuts rather than implicitly treating last received report as current. Group qualification: A consolidated view cannot write member books.

# Integration

~~~text
separately qualified member facts and group policy
   ↓
Accounting reporting date alignment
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

**Proposed; NotRun.** ACC103-09: Given: Two member Books carry equal numbers in different currencies; the group view has valid authorization on only one side. Expected: Keep incomparable or limited match, do not reveal restricted entity IDs, and do not adjust either member's independent ledger. Confirm the reporting date alignment outcome keeps the same scoped evidence reference at the declared cut; unrelated effects remain unchanged.

## As built, 2027-01-02

Built in `consolidation/reporting_date_alignment.rs`. Tested by `a_stale_member_report_is_named`.
