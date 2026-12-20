<!-- Merge eligibility; planned design only, no implementation claimed. -->

# Ownership

This file owns the merge eligibility contract for Offline Sync `merge/validation`. The planned target `src/merge/validation/merge_eligibility.rs` appears in the pinned master at source line 1362. The pinned owner design declares `src/merge/validation/merge_eligibility.rs` at line 1362.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Distinguish equivalent delivery from concurrent inconsistent edits. Clock claims alone must not resolve protected conflicts, and absent records on partial replicas are not deletions. For merge eligibility, distinguish duplicate from divergent revision and keep all competing evidenced variants until approved resolution. Incomplete replica views do not imply absence or deletion.

# Integration

~~~text
validated replica histories and explicit resolution policy
   ↓
Merge eligibility
   ↓
conflict review or eligible owner application
~~~

# Scalability

No semantic limit is imposed on eligible merge eligibility work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ConflictUnresolved`, `IncompleteReplica`, `PolicyUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `replica_id`, `base_revision`, `conflict_ref`, `policy_edition`, `qualified_outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Fixture expected outcome: Two offline edits use the same base and conflicting values. Preserve both pending candidates and keep the protected owner result unchanged until explicit resolution. Module assertion: Record the specific incompatible base or conflicting field as a merge ineligibility reason while keeping both original operation identities.
