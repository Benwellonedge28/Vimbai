<!-- Platform/Offline-Sync checkpoint divergence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the checkpoint divergence contract for Offline Sync `reconciliation/replicas`. The planned target `src/reconciliation/replicas/checkpoint_divergence.rs` appears in the pinned master at source line 1390.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation; no external dispatch, authority change, or financial effect.

# Invariants

Distinguish equivalent delivery from concurrent inconsistent edits. Clock claims alone must not resolve protected conflicts, and absent records on partial replicas are not deletions. For checkpoint divergence, bind original scoped identity and durable evidence; resume only the qualified range or operation. Transport acknowledgment never proves business application or posting.

# Integration

~~~text
validated replica histories and explicit resolution policy
   ↓
Platform/Offline-Sync checkpoint divergence contract
   ↓
conflict review or eligible owner application
~~~

# Scalability

No semantic limit is imposed on eligible checkpoint divergence work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ConflictUnresolved`, `IncompleteReplica`, `PolicyUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `replica_id`, `base_revision`, `conflict_ref`, `policy_edition`, `qualified_outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Two offline edits use the same base and conflicting values. Preserve both pending candidates and keep the protected owner result unchanged until explicit resolution. Verify the checkpoint divergence result tracks its own scoped evidence; an unavailable owner result stays unresolved.
