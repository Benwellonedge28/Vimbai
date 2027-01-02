<!-- Manifest Parser; planned design only, no implementation claimed. -->

# Ownership

This file owns the manifest parser verification fixture for Books `tests/fuzz`. The pinned owner design declares `tests/fuzz/manifest_parser.rs` at line 1867.

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport.

# Invariants

Check original identities and scoped joins as well as counts. Keep legacy profile labels and unknown values round-trippable. No upgrade replaces a verified history record without linked evidence. Run manifest parser with isolated synthetic data; capture owned outcomes and cross-scope negative assertions. A benchmark cannot qualify semantic acceptance.

# Integration

~~~text
pinned legacy records and module verification fixtures
   ↓
Manifest Parser
   ↓
cutover and compatibility review
~~~

# Scalability

No semantic limit is imposed on eligible manifest parser work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `AmbiguousProfile`, `AcceptanceNotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `legacy_record_id`, `target_book_id`, `profile_mapping_revision`, `verification_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Equal Book counts but crossed owner IDs fail cutover; test all six launch profiles and unmapped legacy tiers without deleting historical records. At the manifest parser boundary, verify that run manifest parser with isolated synthetic data; capture owned outcomes and cross-scope negative assertions. Record unfinished coverage separately.

## As built, 2027-01-02

Built in `manifest_parser.rs`. Tested by `edited_manifests_are_refused_or_read_as_what_they_now_say`.
