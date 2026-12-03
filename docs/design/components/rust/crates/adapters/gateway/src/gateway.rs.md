

# Local gateway request trust and composition

## 14.1 Document identity

**Work package** Local gateway request trust and composition · P2, P6, P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/adapters/gateway/src/gateway.rs` · **Design path** `docs/design/components/rust/crates/adapters/gateway/src/gateway.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `a7b31bc8c3d1bd1f651cfede4bacc71f5fcf1dda` · **Review** Complete pinned file read, with named consumer boundaries reconciled where identified

**Authority and responsible component** Rust gateway adapter owns local verified request context. API/tenancy own protected authorization.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

## 14.2 Purpose and scope

Standardize local-runtime and sync-server request validation, path mapping and transport context without duplicating tenancy or identity policy.

## 14.3 Existing implementation

`check` skips authentication using OPEN prefixes, verifies bearer tokens with a shared secret on other paths, asks engine membership when a Book header arrives, rejects unserved mounts, injects user header and rewrites path. OPEN returns before identity header sanitation. The membership subrequest calls the records router. Source shows signed token validation, with no explicit credential kind check in this function.

## 14.4 Architectural design

Sanitize reserved headers at entry, including public routes. Match service operation exactly after safe path mapping. Verify credential category through the shared identity interface. Carry private verified context to the engine. Treat caller Book data as selector rather than proof.

## 14.5 Directory and file structure

`gateway.rs` applies the adapter. `addresses.rs` supplies validated mapping. API defines route metadata, membership and receipt checks. Local-runtime/sync compose private context.

## 14.6 File-level specifications

Propose `check_request(request, profile, verifier, compiled_routes) -> Result<CheckedRequest, GatewayError>` where the returned request contains the opaque verified context and normalized route. A membership service call passes a scoped internal proof.

## 14.7 Behavioural contracts

Resolve one path and applicable operation → sanitize metadata → check approved public status or require verified context → pass to canonical tenancy check within the engine → issue no independent privilege. Binding checks apply before ambiguous scopes or replay lookups. Preserve method/query through a validated rewrite.

## 14.8 Data contracts

Carry issuer, audience, credential class, subject, deployment, session and expiry through server-owned context. Raw token stays restricted. Profile membership and the route identifier are validated against one manifest.

## 14.9 Financial invariants

The gateway cannot post or make financial decisions. Authorized API integration remains mandatory for local and synced writes.

## 14.10 Error handling

Use typed errors for malformed/missing bearer, invalid proof, excluded route, unknown route and authority unavailable. External responses remain bounded and credential-free.

## 14.11 Integration

Both runtime binaries use `gateway::check`. API protected route must validate the same resolved scope and context, including internal lookups. Compare behavior with Go ingress for equivalent verified subjects.

## 14.12 Migration

Migrate header-only downstream consumers to opaque context in parallel with route descriptors. Roll out profile by profile with compatibility fixtures.

## 14.13 Security and privacy

No public path may preserve protected actor metadata. Reject expired or unacceptable token kind, protect against cross-profile confused deputy, and bind membership to request scope.

## 14.14 Resource management

Use manifest and configurable request/network budgets. Limit nested/internal membership calls and ensure cancellation propagates. Avoid leaking cross-Book lookup details.

## 14.15 Implementation sequence

Introduce verified context and route directory → migrate request middleware → wire hosted/profile parity → verify protected request effects and recovery.

## 14.16 Verification

Plan `public_route_cannot_forward_reserved_headers`, `protected_route_requires_access_credential_kind`, `scope_binding_survives_rewrite`, and `identity_and_book_authority_failure_refuses_request`.

## 14.17 Acceptance criteria

D4 requires fixed identity verifier interface, route metadata and membership cutover. Acceptance requires real local and sync entry points to uphold the same scope rule and zero effects after refusal.

## 14.18 Outstanding decisions

API route/identity integration and current ADR-010 discrepancies block freeze. No runtime tests executed.
