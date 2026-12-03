

# Hosted ingress identity context

## 14.1 Document identity

**Work package** Hosted ingress identity context · P2, P6, P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `gateway/go/middleware/auth.go` · **Design path** `docs/design/components/gateway/go/middleware/auth.go.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `1184d99a8a1e4d26f2c3b6ce0c2808a0ef9d32cf` · **Review** Complete pinned file read, with named consumer boundaries reconciled where identified

**Authority and responsible component** Go gateway owns hosted transport authentication. Platform identity owns verification policy and API owns authorization.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

## 14.2 Purpose and scope

Validate hosted request transport credentials against an approved issuer profile and forward only verified identity context.

## 14.3 Existing implementation

AuthMiddleware strips named identity headers, applies a prefix-based public exemption, parses bearer, calls utils.ValidateToken and publishes identity, role and permission headers. main.go registers it before BookContextMiddleware. The current interface forwards user attributes in headers.

## 14.4 Architectural design

Use exact registered route and method classification, a configured issuer and allowed access credential types. Send an audience-bound service assertion with verified subject and security revision, or use an approved mutually authenticated forwarding context. Engine validates the trust boundary independently.

## 14.5 Directory and file structure

auth.go owns ingress auth and sanitation. config and utils/jwt.go own configured policy/verification. book_context.go uses the same authenticated context. API tenancy gate owns protected scope checks.

## 14.6 File-level specifications

Propose a verified principal object in Echo context with subject, issuer, audience, expiry, session, strength and authority revision. Verification errors map to typed middleware errors. The forwarded envelope binds canonical route/method/deployment and no raw claim is treated as current permission.

## 14.7 Behavioural contracts

Strip reserved fields first, resolve route classification, accept anonymous only for explicit public method/route, otherwise verify identity, and forward to the next middleware with private context. Ensure asserted metadata cannot be accidentally preserved through aliases.

## 14.8 Data contracts

Selectors are transport inputs. Verified claims are evidence about identity, with authorization sourced from current policy. Use compatible claim fields only while authenticated transport is qualified.

## 14.9 Financial invariants

Ingress has no financial mutation authority. Book admission and scoped transaction rules are required before posting.

## 14.10 Error handling

Refuse missing/bad credentials with redacted 401, unsupported trust profile with startup/config error and unavailable verifier with bounded refusal. Do not return raw verifier errors.

## 14.11 Integration

main.go registers admission before book lookup. Use existing HTTP test harness and implement end-to-end engine assertion validation. Hosted and local routes share the same protected classifications.

## 14.12 Migration

Inventory callers depending on raw headers. Transition only to the approved verified forwarding profile, with both old and new transports audited until deprecation.

## 14.13 Security and privacy

Protect reserved headers at every entry, verify issuer/audience/kind/freshness, use a pinned upstream service identity and preserve redaction. Treat role/permission claims as compatibility metadata until scoped policy says otherwise.

## 14.14 Resource management

Apply configurable header, token and verification budgets. Avoid unnecessary per-request parsing and bound any cache by issuer and policy version.

## 14.15 Implementation sequence

Register route and proof contracts → configure verifier → enforce context transport → migrate downstream consumers → execute hosted API conformance.

## 14.16 Verification

Plan public_route_still_strips_reserved_headers, wrong_token_kind_does_not_enter_protected_route, and observed_authentication_precedes_membership. Use a nonproduction verifier and actual middleware order.

## 14.17 Acceptance criteria

D4 requires approved token/forwarding profiles and complete exact route classification. Integration requires direct API protection and safe audience-bound transport evidence.

## 14.18 Outstanding decisions

Confirm hosted key and trust configuration and transition plans with identity and API. No tests or freeze.
