# Individual file contracts — API, engine, policy and temporal

Proposed contracts, not implemented Rust signatures. All files remain inside Accounting; upstream Common and Calculations design contracts only. Existing source paths retained.

## `src/api/commands.rs`
- Input: Versioned operation envelope, canonical event reference, context and expected revision.
- Output: Validated command or typed rejection.
- Acceptance: Unknown consumer accepted; unsupported schema rejected.
- Boundary: no direct persistence, network, authentication or ledger mutation; use verified authoritative contracts where required.

## `src/api/queries.rs`
- Input: Book scope, effective and knowledge times, snapshot and cursor.
- Output: Scoped query specification.
- Acceptance: Stable pagination; no cross-book leakage.
- Boundary: no direct persistence, network, authentication or ledger mutation; use verified authoritative contracts where required.

## `src/api/outcomes.rs`
- Input: Decision and authoritative receipt references.
- Output: Distinct provisional, rejected, committed and unknown outcomes.
- Acceptance: Timeout never becomes committed.
- Boundary: no direct persistence, network, authentication or ledger mutation; use verified authoritative contracts where required.

## `src/api/capabilities.rs`
- Input: Requested semantic capability and version.
- Output: Supported versions and requirements.
- Acceptance: No consumer allowlist.
- Boundary: no direct persistence, network, authentication or ledger mutation; use verified authoritative contracts where required.

## `src/api/errors.rs`
- Input: Failure category and safe evidence reference.
- Output: Typed error with retry classification.
- Acceptance: No secrets or fabricated success.
- Boundary: no direct persistence, network, authentication or ledger mutation; use verified authoritative contracts where required.

## `src/engine/recognition.rs`
- Input: Canonical economic fact and resolved policy.
- Output: Recognition decision with rationale.
- Acceptance: Invoice alone does not imply revenue.
- Boundary: no direct persistence, network, authentication or ledger mutation; use verified authoritative contracts where required.

## `src/engine/derecognition.rs`
- Input: Recognised position and extinguishment evidence.
- Output: Derecognition decision.
- Acceptance: Partial settlement preserves residual.
- Boundary: no direct persistence, network, authentication or ledger mutation; use verified authoritative contracts where required.

## `src/engine/classification.rs`
- Input: Economic substance and policy.
- Output: Accounting classification referencing Common taxonomy.
- Acceptance: Unknown classification requires review.
- Boundary: no direct persistence, network, authentication or ledger mutation; use verified authoritative contracts where required.

## `src/engine/measurement_policy.rs`
- Input: Measurement evidence and policy.
- Output: Selected basis and delegated measurement request.
- Acceptance: No local valuation formula.
- Boundary: no direct persistence, network, authentication or ledger mutation; use verified authoritative contracts where required.

## `src/engine/treatment.rs`
- Input: Recognition, classification and measurement decisions.
- Output: Coherent treatment plan.
- Acceptance: Conflicting policy blocks preparation.
- Boundary: no direct persistence, network, authentication or ledger mutation; use verified authoritative contracts where required.

## `src/engine/posting_intent.rs`
- Input: Treatment plan and authoritative account references.
- Output: Uncommitted intent for ledger validation.
- Acceptance: Never writes journal directly.
- Boundary: no direct persistence, network, authentication or ledger mutation; use verified authoritative contracts where required.

## `src/engine/recognition_identity.rs`
- Input: Canonical economic occurrence, stable recognition scope and effect identity; policy revision is separate decision evidence, not a uniqueness discriminator.
- Output: Stable semantic identity and conflict evidence.
- Acceptance: Repeated domain observations do not double recognise.
- Boundary: no direct persistence, network, authentication or ledger mutation; use verified authoritative contracts where required.

## `src/policy/resolution.rs`
- Input: Scope, effective date and policy references.
- Output: Applicable policy or indeterminate.
- Acceptance: Missing scope never wildcard.
- Boundary: no direct persistence, network, authentication or ledger mutation; use verified authoritative contracts where required.

## `src/policy/versions.rs`
- Input: Immutable policy version references.
- Output: Historical policy resolution.
- Acceptance: Replay uses original version.
- Boundary: no direct persistence, network, authentication or ledger mutation; use verified authoritative contracts where required.

## `src/policy/precedence.rs`
- Input: Applicable rules and precedence evidence.
- Output: Resolved rule or conflict.
- Acceptance: No silent first-match fallback.
- Boundary: no direct persistence, network, authentication or ledger mutation; use verified authoritative contracts where required.

## `src/policy/transitions.rs`
- Input: Old/new policy and transition evidence.
- Output: Prospective or retrospective treatment plan.
- Acceptance: No rewriting committed history.
- Boundary: no direct persistence, network, authentication or ledger mutation; use verified authoritative contracts where required.

## `src/policy/judgments.rs`
- Input: Judgment evidence and approval references.
- Output: Traceable judgment decision.
- Acceptance: Unapproved material judgment blocked.
- Boundary: no direct persistence, network, authentication or ledger mutation; use verified authoritative contracts where required.

## `src/temporal/as_of.rs`
- Input: Effective time, knowledge time and snapshot.
- Output: Temporal selection contract.
- Acceptance: Late evidence does not alter earlier knowledge view.
- Boundary: no direct persistence, network, authentication or ledger mutation; use verified authoritative contracts where required.

## `src/temporal/period_governance.rs`
- Input: Period policy and requested operation.
- Output: Period restriction decision.
- Acceptance: Reporting does not require close.
- Boundary: no direct persistence, network, authentication or ledger mutation; use verified authoritative contracts where required.

## `src/temporal/continuous.rs`
- Input: Changed facts and snapshot references.
- Output: Incremental accounting evaluation plan.
- Acceptance: Equivalent full recomputation.
- Boundary: no direct persistence, network, authentication or ledger mutation; use verified authoritative contracts where required.

## `src/temporal/historical_replay.rs`
- Input: Historical inputs and versions.
- Output: Reproduced decision or explicit evidence gap.
- Acceptance: No current-rate substitution.
- Boundary: no direct persistence, network, authentication or ledger mutation; use verified authoritative contracts where required.

