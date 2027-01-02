<!-- Verification / envelope verification; planned design only, no implementation claimed. -->

# Ownership

This file owns the envelope verification contract for Books `verification`. The planned target `src/verification/envelope_verification.rs` appears in the [pinned master](../../BOOKS-DESIGN.md) at source line 1535.

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport. No protected effect is executed here.

# Invariants

Check original identities and scoped joins as well as counts. Keep legacy profile labels and unknown values round-trippable. No upgrade replaces a verified history record without linked evidence. For envelope verification, bind the verification record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states. Only original scoped Book evidence qualifies history; it cannot enable sync, activate a writer, or change access.

# Integration

~~~text
pinned legacy records and module verification fixtures
   ↓
Verification / envelope verification
   ↓
cutover and compatibility review
~~~

# Scalability

No semantic limit is imposed on eligible envelope verification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `AmbiguousProfile`, `AcceptanceNotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `legacy_record_id`, `target_book_id`, `profile_mapping_revision`, `verification_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/verification/envelope_verification.rs, use an isolated fixture for this contract: For envelope verification, bind the verification record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.

## As built, 2027-01-02

Built in `envelope_verification.rs`. Tested by `an_envelope_with_no_slots_fails`.
