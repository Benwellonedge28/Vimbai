

# Access policy administration and evaluation evidence

## 14.1 Document identity

**Work package** Access policy administration and evaluation evidence · P2, P6

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/domains/security/src/zero_trust.rs` · **Design path** `docs/design/components/rust/crates/domains/security/src/zero_trust.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `24d9da3e1669bfb46a358e6e7b57eee0cc80d2a2` · **Review** Complete source and zero_trust_http.rs reviewed. Associated record handlers and bindings inspected.

**Authority and responsible component** Security domain owns AccessPolicy and AccessAttempt administration. API authorization and platform policy engines own protected-request admission.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

## 14.2 Purpose and scope

Own versioned Book policy administration, compatibility evaluation, and protected decision evidence access. Existing evaluation is a simulation of supplied facts. Actual protected operations use verified functions in the platform/access boundary.

## 14.3 Existing implementation

`set_access_policy`, `replace_policy`, `delete_policy` and `access_policies_held` operate through Records. `evaluate_access` evaluates caller-supplied roles, clearance, MFA, IP and timestamp, picks the earliest matching policy from a capped list and writes an AccessAttempt. Unknown clearance maps to rank zero. `attempts_for_user` filters a capped result set in memory. `zero_trust_http.rs` uses the raw record router with MemoryGraph, proving the intended compatibility surface only when run.

## 14.4 Architectural design

Keep policy admin and simulation distinct from live enforcement. Admin issues scoped revisioned policy mutations and may run test evaluations explicitly marked synthetic. Live audit entries originate only from the authority that actually evaluated or committed. Admin audit queries return authorized redacted evidence using scoped pagination.

## 14.5 Directory and file structure

`zero_trust.rs` owns existing domain shapes and public operations. API `records.rs` adapts the access-policy, evaluate and attempt routes. `tests/zero_trust_http.rs` keeps hosted compatibility cases; add actual guarded route cases to the API test harness. ABAC/RBAC and tenancy retain canonical rule/membership behavior.

## 14.6 File-level specifications

Propose `save_policy(grant, scope, draft, expected_revision) -> Result<PolicyRevision, DomainError>`, `simulate(grant, scope, snapshot, synthetic_facts) -> Result<SimulationResult, DomainError>` and paginated `list_attempts(audit_grant, scoped_query, cursor)`. A SimulationResult cannot satisfy an admission check or produce a grant. Publish typed policy fields and return stable evidence identifiers.

## 14.7 Behavioural contracts

Validate the whole policy and action binding before publication. Deny publication with unknown clearance or stale revision. Audit each policy mutation, with approval where required. Keep simulated records tagged separately and route trusted enforcement evidence through the authorized commit outbox. Use canonical scoped cursor semantics and deterministic ordering.

## 14.8 Data contracts

Retain existing record IDs. Introduce explicit schema/revision, relationship to scope, recorded actor and provenance class. Authority-issued audit time and sequence govern actual decisions. Client time, roles or attributes are simulation input and cannot establish trusted facts. Keep effect explanation metadata distinct from credentials and financial payloads.

## 14.9 Financial invariants

Policy evaluation and simulation write no ledger entries. Posting authorization comes through scoped domain operation and ledger validation with storage fencing. Policy versions referenced by financial receipts remain interpretable.

## 14.10 Error handling

Return validation errors for unknown labels, malformed types and unavailable required facts. Stale revisions conflict. Unauthorized list and cross-scope access fail without exposing evidence. Internal ingestion failure does not create a synthetic trusted approval or audit record.

## 14.11 Integration

Retain the existing route family through versioned compatibility. Domain policy CRUD integrates with approved grants and store receipts, while `api-server/src/tenancy_gate.rs` handles protected admission. Connect ABAC evidence through a single composition contract instead of adding a second rule authority in the domain.

## 14.12 Migration

Preserve and label existing attempts as legacy evidence of evaluations with supplied facts. Import legacy policies under a reviewed mapping for `standard` clearance, multiple matching rules and missing defaults. Publish new policy revisions only after owner approval. Preserve recoverable original records and audit references.

## 14.13 Security and privacy

Restrict policy administration, evaluation and evidence retrieval independently. Source IP is trusted transport evidence for enforcement only when assertions are verified. Redact credentials, protected network details and policy information from unauthorized projections. Use unknown and invalid labels as explicit errors.

## 14.14 Resource management

Replace the fixed 1,000-record policy window with complete evaluation under a configurable work budget and cursor-based lists. Treat oversized or malformed limit values as typed validation failures. Bound audit size and protected query work without dropping relevant rules silently.

## 14.15 Implementation sequence

Approve legacy mapping and operation ownership → implement versioned policy and simulation separation → integrate actual evidence and scoped queries → run guarded API/provider conformance.

## 14.16 Verification

Plan `simulated_result_cannot_authorize_mutation`, `synthetic_attempts_are_distinct_from_enforcement_evidence`, `unknown_clearance_refuses_policy_publication`, `all_applicable_rules_are_covered_or_evaluation_refuses` and `scoped_audit_does_not_leak_other_books`. Keep existing tests as compatibility evidence and add true hosted and local boundary fixtures.

## 14.17 Acceptance criteria

D4 requires scoped CRUD authority, compatibility version and legacy mapping. Acceptance requires privileged operations to use only verified context, complete policy evaluation or typed refusal, and an authoritative audit trail from actual entry points.

## 14.18 Outstanding decisions

Resolve legacy route compatibility and how existing attempts appear to authorized auditors. Confirm current policy precedence, ownership and classifications before cutover. No tests or freeze executed.
