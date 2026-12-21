<!-- Convergence / convergence comparison; planned design only, no implementation claimed. -->

# Ownership

This file owns the convergence comparison contract for Offline Sync `convergence`. The planned target `src/convergence/convergence_comparison.rs` appears in the [pinned master](../../OFFLINE-SYNC-DESIGN.md) at source line 1413.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation. No protected effect is executed here.

# Invariants

Distinguish equivalent delivery from concurrent inconsistent edits. Clock claims alone must not resolve protected conflicts, and absent records on partial replicas are not deletions. For convergence comparison, distinguish duplicate from divergent revision and keep all competing evidenced variants until approved resolution. Incomplete replica views do not imply absence or deletion. Keep locally recorded, staged, independently accepted and historical states distinct. This companion cannot initiate sync, replication, or owner effects.

# Integration

~~~text
validated replica histories and explicit resolution policy
   ↓
Convergence / convergence comparison
   ↓
conflict review or eligible owner application
~~~

# Scalability

No semantic limit is imposed on eligible convergence comparison work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ConflictUnresolved`, `IncompleteReplica`, `PolicyUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `replica_id`, `base_revision`, `conflict_ref`, `policy_edition`, `qualified_outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/convergence/convergence_comparison.rs, use an isolated fixture for this contract: For convergence comparison, distinguish duplicate from divergent revision and keep all competing evidenced variants until approved resolution. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
