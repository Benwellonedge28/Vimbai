# File Contracts Execution Extensions Compatibility

Proposed logical contracts, not implemented Rust or verified upstream signatures. Use canonical Common types, admitted Calculations only, and existing ledger authorities. No consumer-specific dispatch.

## src/execution/

`mod.rs` exposes the approved group interface only; no business logic.

### ports.rs
- Input: Explicit trusted context and versioned dependency capabilities.
- Output: Validated dependency bindings.
- Boundary: No consumer-specific adapters or invented upstream signatures.
- Acceptance: Missing required capability yields typed blocker.
- Failure: typed reason with evidence reference; no fabricated result or implicit commit.

### submission.rs
- Input: Authorised intent and stable operation identity.
- Output: Submission status and receipt reference.
- Boundary: Core validates; adapter commits; no direct independent write.
- Acceptance: Timeout does not imply failure or success.
- Failure: typed reason with evidence reference; no fabricated result or implicit commit.

### outcome_resolution.rs
- Input: Operation identity and authoritative receipt evidence.
- Output: Committed, rejected or unknown outcome.
- Boundary: Verify receipt binding through authoritative contracts.
- Acceptance: Conflicting receipt cannot mark posted.
- Failure: typed reason with evidence reference; no fabricated result or implicit commit.

### provisional.rs
- Input: Local evidence, policy snapshot and connectivity state.
- Output: Clearly provisional decision with unresolved prerequisites.
- Boundary: No global finality claim or replication engine.
- Acceptance: Disconnected evaluation cannot masquerade as committed.
- Failure: typed reason with evidence reference; no fabricated result or implicit commit.

### recovery.rs
- Input: Unknown outcome, original identity and recovery evidence.
- Output: Resolved outcome or safe retry instruction.
- Boundary: Never generate replacement identity for uncertain commit.
- Acceptance: Crash after commit resolves original receipt.
- Failure: typed reason with evidence reference; no fabricated result or implicit commit.

## src/extensions/

`mod.rs` exposes the approved group interface only; no business logic.

### registry.rs
- Input: Versioned treatment descriptor and trusted approval evidence.
- Output: Accounting treatment reference.
- Boundary: No consumer-name dispatch or arbitrary executable payload.
- Acceptance: Unknown treatment explicitly unsupported.
- Failure: typed reason with evidence reference; no fabricated result or implicit commit.

### validation.rs
- Input: Descriptor, policy scope and dependency requirements.
- Output: Admission result and reasons.
- Boundary: No bypass of core invariants or security.
- Acceptance: Conflicting scope or missing dependency rejected.
- Failure: typed reason with evidence reference; no fabricated result or implicit commit.

### compatibility.rs
- Input: Requested contract version and supported capabilities.
- Output: Negotiated compatible contract or typed error.
- Boundary: No silent downgrade of accounting semantics.
- Acceptance: Unsupported mandatory feature rejected.
- Failure: typed reason with evidence reference; no fabricated result or implicit commit.

## src/compatibility/

`mod.rs` exposes the approved group interface only; no business logic.

### legacy_api.rs
- Input: Existing public request and trusted context.
- Output: Equivalent neutral command or query.
- Boundary: Preserve signatures until callers migrated; no fabricated defaults.
- Acceptance: Regression fixtures compare valid legacy outcomes.
- Failure: typed reason with evidence reference; no fabricated result or implicit commit.

### migration.rs
- Input: Legacy record references, mapping and checkpoint.
- Output: Migration intent and reconciliation evidence.
- Boundary: No destructive rewrite or duplicate posting.
- Acceptance: Interrupted migration resumes with same identity.
- Failure: typed reason with evidence reference; no fabricated result or implicit commit.

### historical_results.rs
- Input: Historical snapshot, original policy and evidence.
- Output: Reproduced result or explicit limitation.
- Boundary: Do not apply current policy retroactively by default.
- Acceptance: Original and restated results remain distinguishable.
- Failure: typed reason with evidence reference; no fabricated result or implicit commit.
