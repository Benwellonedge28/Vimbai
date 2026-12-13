# Common security and trust-boundary qualification — Batch 56

Status: proposed design, not implementation evidence. Source basis: pinned commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, inspections in Batches 50–54. No fresh repository fetch in this batch. Existing source names below are relative to Common unless noted.

## ST-01 — Untrusted input validation

Evidence anchor: `money.rs, document_money.rs, dates.rs` (previous inspection; consumer impact unverified).

Requirement: Validate syntax, type, magnitude and semantic domain before evaluation; distinguish absent from malformed. Wire owns decoding, Common owns value invariants.

Acceptance evidence: Malformed JSON types, invalid dates and nonfinite numbers produce typed errors; no zero fallback.

Failure disposition: stop the affected authoritative operation, retain safe diagnostic context, and do not promote readiness until the consumer tests pass.

## ST-02 — Cryptographic integrity

Evidence anchor: `hash.rs` (previous inspection; consumer impact unverified).

Requirement: Preserve SHA-256 digest bytes; qualify a maintained streaming implementation against historical vectors. Ledger Core retains its hash-chain protocol.

Acceptance evidence: Independent known-answer vectors, chunk boundaries and historical digest parity; reject unsupported algorithm identifiers.

Failure disposition: stop the affected authoritative operation, retain safe diagnostic context, and do not promote readiness until the consumer tests pass.

## ST-03 — Reference authenticity

Evidence anchor: `iso_currencies.rs, fx.rs` (previous inspection; consumer impact unverified).

Requirement: Require version, source, effective interval and digest of immutable reference snapshots. Platform security verifies signatures and trust roots; Common consumes verified evidence.

Acceptance evidence: Tampered, expired or mismatched snapshots rejected according to explicit policy; historical snapshots remain reproducible.

Failure disposition: stop the affected authoritative operation, retain safe diagnostic context, and do not promote readiness until the consumer tests pass.

## ST-04 — Sensitive information

Evidence anchor: `lib.rs secret_from_environment, secret_from` (previous inspection; consumer impact unverified).

Requirement: Move secret resolution toward platform security through compatible migration; never include secret values in errors or traces. Common must not own key custody.

Acceptance evidence: Redaction tests with sentinel secrets; verify existing token issuer/verifier compatibility before removing helpers.

Failure disposition: stop the affected authoritative operation, retain safe diagnostic context, and do not promote readiness until the consumer tests pass.

## ST-05 — Supply-chain security

Evidence anchor: `Cargo.toml, workspace Cargo.toml` (previous inspection; consumer impact unverified).

Requirement: Review dependency provenance, licenses, features and lockfile; use reproducible locked builds and vulnerability review. CI owns enforcement.

Acceptance evidence: Recorded dependency graph, advisory review and locked build evidence; no unapproved dependency changes.

Failure disposition: stop the affected authoritative operation, retain safe diagnostic context, and do not promote readiness until the consumer tests pass.

## ST-06 — Numerical resource abuse

Evidence anchor: `money.rs, normal.rs, hash.rs` (previous inspection; consumer impact unverified).

Requirement: Validate decimal exponent, digit count and computational work against caller-provided budgets before expensive allocation; bounded streaming where possible. Runtime owns admission.

Acceptance evidence: Adversarial exponent and payload tests return controlled resource errors without publishing partial values.

Failure disposition: stop the affected authoritative operation, retain safe diagnostic context, and do not promote readiness until the consumer tests pass.

## ST-07 — Offline trust

Evidence anchor: `fx.rs, iso_currencies.rs, clock.rs` (previous inspection; consumer impact unverified).

Requirement: Pin trusted snapshots and distinguish historical validity from freshness for new operations; no network requirement for replay.

Acceptance evidence: Offline replay matches pinned results; stale reference for new operations fails or is explicitly qualified under policy.

Failure disposition: stop the affected authoritative operation, retain safe diagnostic context, and do not promote readiness until the consumer tests pass.

## ST-08 — Replay and substitution

Evidence anchor: `ids.rs, document_money.rs, fx.rs` (previous inspection; consumer impact unverified).

Requirement: Bind evidence to purpose, currency pair, effective date and version; do not treat service_id as authentication or idempotency proof. Application and Ledger Core own transactional replay protection.

Acceptance evidence: Wrong pair, purpose or version rejected; duplicate submission tests belong to authoritative consumers.

Failure disposition: stop the affected authoritative operation, retain safe diagnostic context, and do not promote readiness until the consumer tests pass.

## ST-09 — Independent verification

Evidence anchor: `hash.rs, money.rs, normal.rs` (previous inspection; consumer impact unverified).

Requirement: Use independent test oracles and negative fixtures; record algorithm and reference versions. Do not certify correctness from self-comparison.

Acceptance evidence: Known-answer tests, differential decimal and numerical tests, reproducible evidence on supported targets.

Failure disposition: stop the affected authoritative operation, retain safe diagnostic context, and do not promote readiness until the consumer tests pass.

## ST-10 — Failure propagation

Evidence anchor: `ledger.rs, document_money.rs, lib.rs` (previous inspection; consumer impact unverified).

Requirement: Preserve typed causes and safe diagnostics; no fallback from invalid evidence to trusted values. Domains own quarantine decisions; runtime owns retry policy.

Acceptance evidence: End-to-end negative tests show no posting or partial publication on invalid evidence; retry only explicitly transient failures.

Failure disposition: stop the affected authoritative operation, retain safe diagnostic context, and do not promote readiness until the consumer tests pass.

## Migration and release gates

Inventory actual callers before changing public signatures. Introduce checked interfaces alongside compatibility wrappers; classify wrappers as non-authoritative until qualified. Compare historical digests and monetary results before switching consumers. Preserve old decoding for historical records, not for new invalid inputs. Roll back consumer routing on parity failure; never rewrite posted records. Security, identity, RBAC/ABAC, runtime and ledger owners retain enforcement authority. ST contracts supplement the original OVL/CO/DA/FC registers; exact per-finding mapping remains open. D4 requires executable evidence, not this document.


## Batch 71 — Operational diagnostics
Use allowlisted diagnostic metadata; reject raw secrets and unbounded input echoes. Correlation identifiers are not authorization evidence. See `OBSERVABILITY-DIAGNOSTICS-QUALIFICATION.md`.


## Batch 72 policy qualification
CP-10 moves secret acquisition to deployment/security with alias compatibility and redaction. See `assurance/CONFIGURATION-POLICY-EXTENSIBILITY-QUALIFICATION.md`.
