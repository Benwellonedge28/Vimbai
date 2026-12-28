# Ownership

This file owns integrated readiness for 519 shared Runtime and 32 Local Runtime companions at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`. New runtime cases are proposed and have not run.

# Does not own

This file does not certify production readiness, own security or financial policy, authorize external work or replace operating-system, store, synchronization or domain owners.

# Invariants

The shared Runtime directory is design-only at this pin. The existing [Local Runtime main](../../../apps/local-runtime/src/main.rs) is executable, uses shared gateway handlers and exposes a core/full profile rather than a second ledger. Keep existing behavior while separating available capabilities, readiness, accepted work and independently evidenced commits.

# Integration

```text
Owned isolated fixtures and existing provider contracts
   ↓
Runtime and Local Runtime acceptance
   ↓
implementation and upgrade gates
```

Sequence: scoped configuration and current policy; lifecycle/concurrency; durable recovery; distributed/provider gates; then compatible app support and verified rollout.

# Scalability

No semantic limit is imposed on legitimate workloads. Test bounded native concurrency and explicit CPU, memory, queue and I/O budgets under defined policies.

# Determinism

Freeze scoped original IDs, qualified authority editions, seeds, replica snapshots and monotonic timing in tests; compare closed outcomes separately from unfinished work.

# Resource safety

Use safe Rust and inert owned synthetic providers. Do not contact external targets, transfer money or run unapproved live operations in tests.

# Errors

Track Passed, Failed, Blocked and NotRun individually; a healthy process or green docs check is not proof of a protected operation.

# Serialization

Fixtures carry exact scoped IDs, immutable revision, explicit durations/time basis and durable receipt kinds. Secrets stay outside descriptors.

# Testing

## Handoff qualification

An alive process with a failed durability probe is not Ready. Inject a draining worker and verify no additional admission and a join of owned children, with unrelated scope quotas unchanged. All named cases below are proposed and remain NotRun; existing Rust or API behavior does not constitute qualification. Execute them only in isolated synthetic fixtures.

The owner path is design-only at the verified draft head; no crate build or feature implementation is asserted.

## D147-A

**Startup, compatibility and resource ownership (NotRun).** Prepare approved revision 7 requiring local durable storage. Store opens but cannot establish required durability, so report alive/not ready; do not pretend sequestered or fallback storage is approved. Withdraw the prior snapshot only after a complete authorized activation. Cancellation joins owned native children and releases their own quotas without changing unrelated scopes.

## D147-B

**Scope, secrecy and revocation (NotRun).** Under fixture Book A authorize labeled task X using Security decision 5. Book B has the same label X but different ID and scope; deny reuse. When decision 6 revokes entry, disable new claims and preserve already confirmed receipts without restoring revoked permissions. Logs expose only approved opaque references. Exercise Personal, Household, Community, Hustle, Sole Trader and Company without profile-derived authority.

## D147-C

**Native concurrency, fairness and draining (NotRun).** Admit independent owned tasks under finite execution budget with competing same-scope claims. An overloaded queue defers rather than silently drops work. Stop admission, cooperatively cancel or join children at a bounded drain deadline; report unfinished or unknown separately. Accepted messages, partial local state and durable owner outcomes are never treated as one state.

## D147-D

**Offline recovery and backup integrity (NotRun).** On disconnect, allow permitted local draft while protected external effect remains unconfirmed. If original operation U committed at owner but reply was lost, resume checks by U and applies at most once. A backup with same manifest but failed isolated restore does not activate. Verify exact IDs, scope and owner states after restore, not just counts.

## D147-E

**Partition, scoped epoch and locality (NotRun).** During synthetic loss of an owned peer, old epoch 12 must not write after approved promotion to 13. A successful transport response is not commit. Replication sent/received work does not allow unsafe failover without qualified applied/verified coverage. Deny proposed node outside approved residency even if capacity is free.

## D147-F

**Measurements versus readiness (NotRun).** Simulate an owned workload with latency within target but missing durable provider. Health remains not ready for that capability; report proven timing and operational readiness separately. An adaptive tuning trial may change only explicitly authorized reversible control. With unsupported config retain last approved safe edition.

## D147-G

**Resilience, restart and upgrade (NotRun).** Enqueue a scoped operation, interrupt just before and just after owner persistence respectively. Use original intent to distinguish absent, committed and unknown; no duplicate owner effect or retry of altered intent. An approved upgrade that lacks compatible storage schema must block before activation. Queue loss causes explicit coverage failure.

## D147-H

**Conformance and fault fixtures (NotRun).** Compare independently qualified source, recovery, and final exact operation IDs under serial and concurrent owned synthetic fixtures. Inject cancellation, quota exhaustion, stale authorization and scope mismatch. Verify actual changed-input tests separately from baseline reports; structural documentation verification cannot promote design to runtime pass.

## D147-L

**Local Runtime CLI compatibility (NotRun).** Reproduce existing core/full profile CLI behavior and on-device gateway routing using the shared engine, not alternate financial semantics. Invalid or unrecognized option fails without starting work. A requested backup/restore is not success; missing provider receipt visibly blocks claim. Check data directory and application/instance IDs separately and verify unauthorized commands cannot move or alter a Book.
