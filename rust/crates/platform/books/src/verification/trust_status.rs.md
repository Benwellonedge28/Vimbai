<!-- Verification / trust status; planned design only, no implementation claimed. -->

# Ownership

This file owns the trust status contract for Books `verification`. The planned target `src/verification/trust_status.rs` appears in the [pinned master](../../BOOKS-DESIGN.md) at source line 1543.

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport. No protected action is initiated here.

# Invariants

Check original identities and scoped joins as well as counts. Keep legacy profile labels and unknown values round-trippable. No upgrade replaces a verified history record without linked evidence. For trust status, bind the verification record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states. Return internal administrative evidence only. Archived authority never activates a writer, sync, or posting. For profile-sensitive branches test Personal, Household, Community, Hustle, Sole Trader and Company without silently relabeling ambiguous legacy profiles.

# Integration

~~~text
pinned legacy records and module verification fixtures
   ↓
Verification / trust status
   ↓
cutover and compatibility review
~~~

# Scalability

No semantic limit is imposed on eligible trust status work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `AmbiguousProfile`, `AcceptanceNotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `legacy_record_id`, `target_book_id`, `profile_mapping_revision`, `verification_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Use positive and violating scoped fixtures for this rule: For trust status, bind the verification record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states. Replay in the same scope using one incompatible source edition and verify the original qualified result is retained. For profile-sensitive branches test Personal, Household, Community, Hustle, Sole Trader and Company without silently relabeling ambiguous legacy profiles.

## As built, 2027-01-02

Built in `trust_status.rs`. Tested by `one_failed_check_withholds_verification`.
