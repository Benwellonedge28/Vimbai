<!-- Merge / sequence merge; planned design only, no implementation claimed. -->

# Ownership

This file owns the sequence merge contract for Offline Sync `merge/strategies`. The planned target `src/merge/strategies/sequence_merge.rs` appears in the [pinned master](../../../OFFLINE-SYNC-DESIGN.md) at source line 1350.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation. No protected effect is executed here.

# Invariants

Distinguish equivalent delivery from concurrent inconsistent edits. Clock claims alone must not resolve protected conflicts, and absent records on partial replicas are not deletions. For sequence merge, bind original scoped identity and durable evidence; resume only the qualified range or operation. Transport acknowledgment never proves business application or posting. Keep locally recorded, staged, independently accepted and historical states distinct. This companion cannot initiate sync, replication, or owner effects.

# Integration

~~~text
validated replica histories and explicit resolution policy
   ↓
Merge / sequence merge
   ↓
conflict review or eligible owner application
~~~

# Scalability

No semantic limit is imposed on eligible sequence merge work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ConflictUnresolved`, `IncompleteReplica`, `PolicyUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `replica_id`, `base_revision`, `conflict_ref`, `policy_edition`, `qualified_outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/merge/strategies/sequence_merge.rs, use an isolated fixture for this contract: For sequence merge, bind original scoped identity and durable evidence; resume only the qualified range or operation. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
