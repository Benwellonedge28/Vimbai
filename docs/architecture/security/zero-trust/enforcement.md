# Enforcement contract
Status: D2 candidate. Proposed interface, not existing exports. Safe Rust only. Source-specific target: rust/crates/domains/security/src/zero_trust.rs; adapter placement pending route audit.

## Types and interface
```rust
pub enum Verdict { Deny, PendingApproval, Permit }
pub enum GateError { InvalidInput, UnknownClassification, ScopeMismatch, StaleSnapshot, Unavailable, BudgetExhausted, AuditUnavailable, Conflict }
pub struct Binding { pub scope: String, pub subject: String, pub resource: String, pub action: String, pub operation_digest: [u8;32], pub policy_revision: String, pub identity_revision: String, pub expires_at_us: i64 }
pub struct Evaluation { pub verdict: Verdict, pub binding: Binding, pub reasons: Vec<String>, pub obligations: Vec<String> }
```
These are logical boundary shapes; canonical IDs and digest algorithm identifiers must replace provisional string/byte fields after shared-type audit. VerifiedContext must be opaque outside trusted authentication adapter, not deserializable from request JSON. Proposed operations: evaluate(&VerifiedContext, &Operation, &PolicySnapshot, &Budget) -> Result<Evaluation, GateError>; commit(&VerifiedContext, &Operation, &Evaluation) -> Result<Receipt, GateError>. Permit is not a bearer credential; resource owner revalidates binding.

## Algorithm
1. Parse canonical action/resource and resolve Book from verified context; reject ambiguity, mismatch and untrusted claims. Require explicit anonymous identity only for public policy.
2. Capture trusted time, policy/identity revisions and resource revision. Reject expired or revoked identity; missing trusted time is unavailable for time-dependent grants.
3. Enumerate complete matching policy snapshot with stable cursor and configured work budget. Reject truncated, inconsistent or malformed snapshots. Unknown classification in either subject or policy is error, not rank zero. Classification registry defines comparison; incomparable labels deny.
4. Apply mandatory isolation, RBAC and ABAC gates; explicit deny wins; missing grant denies; invalid/missing required attribute denies. Warnings are evidence, approvals are pending until verified against exact operation digest and current revision. No first-match bypass. IP is supplemental trusted transport evidence, never identity.
5. Sort reasons by stable rule ID and reason code. Record decision with trusted time and scoped pseudonymous identifiers; never log credentials. Permit only when all required gates pass.
6. At commit recheck revision, expiry, scope, digest and approval consumption under transaction or equivalent fenced protocol. Persist mutation, receipt and audit outbox atomically. If impossible, deny mutation. Retry same idempotency key returns original receipt only for same authorized operation; mismatched digest conflicts. No automatic privilege elevation.

## Resilience and resources
Use per-Book budgets for pages, bytes, CPU and concurrency; checked arithmetic; no fixed policy-count ceiling. Exhaustion is explicit error, not partial allow. Audit outage blocks protected mutation; read-only access requires configured durable local evidence. Offline permits are locally issued, scoped and expiring; remote revocation freshness cannot be guaranteed during partition, so high-risk operations requiring fresh remote authority remain pending. Recovery replays durable outbox without reexecuting mutation. No cross-tenant shared mutable policy state. Audit retention and encryption follow local policy; no mandatory telemetry.

## Acceptance cases
E1 forged roles/MFA in body never change verdict. E2 later deny defeats earlier allow regardless of insertion order. E3 unknown clearance rejects both policy creation and evaluation. E4 policy beyond record 1000 participates or evaluation errors explicitly. E5 missing approval yields PendingApproval and no mutation. E6 policy revision change between evaluation and commit yields Conflict. E7 same operation retry produces one receipt and one mutation. E8 cross-Book identifier collision denies without revealing existence. E9 audit write failure leaves mutation uncommitted. E10 offline expired grant denies. E11 budget exhaustion never permits. E12 two independent Books continue independently when one policy store fails. Tests not executed.


## Batch 386 — Enforcement ownership, deployment and commit

This supplement places the earlier logical contracts at the observed repository boundaries. The existing security-domain evaluation endpoint accepts simulation facts. Its Boolean result and attempt rows cannot carry live enforcement authority. The ADR-010 membership discrepancy and the complete route/worker/consumer inventory remain open. The diagram describes the proposed protected operation path.

```mermaid
flowchart TD
    H["Hosted ingress"] --> I["Verified identity context"]
    L["Local ingress"] --> I
    I --> T["Route and tenancy scope"]
    T --> R["Baseline permission"]
    R --> P["Policy restrictions"]
    P --> A{"Approval outstanding"}
    A -->|Yes| W["Pending approval"]
    A -->|No| D["Authorized domain operation"]
    D --> S["Scoped commit and audit"]
```

A refusal at identity, tenancy, permissions or policy stops the path. Hosted ingress binds verified service identity and route audience across the process boundary. The local gateway passes an opaque in-process extension through the same composition. This gate remains an API responsibility when serving direct traffic or when gateway ingress is in use. Work tools and workers require separately issued, action-scoped contexts. Transport metadata cannot establish a protected grant.

The current `tenancy::access::allows` fallback and ADR-010 must be reconciled before cutover. RBAC evaluates baseline permissions only. ABAC supplies independently verified restrictions and required approvals. An operation with a valid baseline and policy result continues into domain and ledger validation. Commit or disclose a receipt only under the current authorized scope. For financial mutations and critical identity transitions, recheck sealed policy, membership, resource and identity revisions and bound expiry inside the storage write fence. Persist the outcome, audit and any approval consumption together. Receipt resolution after ambiguous acknowledgement follows the scoped storage contract. Offline authority is governed by locally verifiable expiry and revocation watermarks; disconnected actions requiring fresher evidence remain pending or refused according to the approved policy.

Acceptance requires traceable context from both ingress profiles to the same protected decision, a refused operation producing zero protected effects, approved obligations bound to exactly one normalized command, a stale revision failing at commit, and a legitimate retry returning the existing receipt only after reauthorization. See the [record of open decisions](../../../../review/design-coverage/batch-386.md). No service test or freeze evidence exists for this proposal.
