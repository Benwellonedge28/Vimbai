<!-- Verification / completeness verification; planned design only, no implementation claimed. -->

# Ownership

This file owns the completeness verification contract for Books `verification`. The planned target `src/verification/completeness_verification.rs` appears in the [pinned master](../../BOOKS-DESIGN.md) at source line 1539.

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport. No protected action is initiated by this companion.

# Invariants

Check original identities and scoped joins as well as counts. Keep legacy profile labels and unknown values round-trippable. No upgrade replaces a verified history record without linked evidence. For completeness verification, bind the verification record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states. This boundary only supplies internal administrative metadata or evidence; recovery does not confer current authority or enable sync, posting, or writer promotion. For profile-sensitive branches, exercise Personal, Household, Community, Hustle, Sole Trader and Company separately; no default relabels ambiguous legacy profiles.

# Integration

~~~text
pinned legacy records and module verification fixtures
   ↓
Verification / completeness verification
   ↓
cutover and compatibility review
~~~

# Scalability

No semantic limit is imposed on eligible completeness verification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `AmbiguousProfile`, `AcceptanceNotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `legacy_record_id`, `target_book_id`, `profile_mapping_revision`, `verification_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise a qualifying fixture and one counterexample at this boundary: For completeness verification, bind the verification record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states. The latter must retain prior qualified state and cannot grant authority. For profile-sensitive branches, exercise Personal, Household, Community, Hustle, Sole Trader and Company separately; no default relabels ambiguous legacy profiles.

## As built, 2027-01-02

Built in `completeness_verification.rs`. Tested by `a_missing_segment_is_named`.
