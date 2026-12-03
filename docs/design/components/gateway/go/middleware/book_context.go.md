

# Hosted Book membership lookup and cache

## 14.1 Document identity

**Work package** Hosted Book membership lookup and cache · P2, P6, P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `gateway/go/middleware/book_context.go` · **Design path** `docs/design/components/gateway/go/middleware/book_context.go.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `ede0effe5303bffeebf288ef91bbe78631624dfc` · **Review** Complete pinned file read, with named consumer boundaries reconciled where identified

**Authority and responsible component** Go gateway owns lookup transport and admission cache. Platform tenancy controls membership.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

## 14.2 Purpose and scope

Resolve a Book selector for hosted requests and support bounded gateway hints. A cache entry supplies no durable authorization.

## 14.3 Existing implementation

BookContextMiddleware uses X-User-ID from ingress and X-Book-ID as selector. Cache keys concatenate IDs and cached role/tier remain valid for a 60-second TTL. Lookup issues HTTP to a Book membership path, parses role/tier and emits metadata. Missing Book selectors pass through. Authority revision is absent from current response.

## 14.4 Architectural design

Pass validated reserved selector and verified principal into an authenticated internal lookup with exact path binding. Bind cache identity to deployment, scope, subject and relevant authority revision. Protected API always resolves or validates current evidence before mutation.

## 14.5 Directory and file structure

book_context.go owns gateway-side lookup and hints. auth.go produces host identity context. API and tenancy own dedicated membership projection. Tests live beside the app middleware.

## 14.6 File-level specifications

Use a typed composite cache key and result including requested identities, revision, expiry and approved projection. Interface separates cached routing hint from authoritative permit. Scope lookup transport requires service authentication and authority binding.

## 14.7 Behavioural contracts

First remove gateway-owned unverified Book metadata, validate the selector and classify the route. Authenticated lookup replies must match request scope, subject and deployment. Cache an accepted hint until the earliest expiry or invalidation. Missing, mismatched or rejected responses cannot yield trusted claims.

## 14.8 Data contracts

Persist no records in middleware. Cache has scope, actor, role/tier projection, revision and expiry. Do not treat response fields as canonical without validation.

## 14.9 Financial invariants

Gateway cache cannot authorize a journal operation or receipt disclosure. Current membership revision is required at protected store fences.

## 14.10 Error handling

Distinguish absence/ineligible, invalid projection, deadline, dependency unavailable and stale hints. Avoid disclosing foreign scope details in user messages.

## 14.11 Integration

Verify registration after auth, HTTP context cancellation and API internal lookup contracts. Keep Go transport behavior compatible with the local gateway under the same engine rules.

## 14.12 Migration

Introduce versioned lookup responses and remove legacy hints from privileged decisions. Keep legacy formatting only for verified response consumers while the API changes are qualified.

## 14.13 Security and privacy

Restrict internal URL and Book selector binding and require protected service identity. Use revision/expiry with invalidation. Fail closed on authority uncertainty. Protect party metadata.

## 14.14 Resource management

Configure cache size and lookup deadline with bounded concurrent work. Evict expired hints and respect per-deployment privacy. No fixed Book count.

## 14.15 Implementation sequence

Pin membership API and assertion contracts → introduce protected lookup/typed cache → update API forwarding → verify cancellation and stale-role behavior across hosts.

## 14.16 Verification

Plan stale_membership_hint_cannot_authorize_write, lookup_response_must_match_book_and_subject, bounded_cache_does_not_keep_expired_entries and failed_lookup_does_not_forward_privileged_metadata.

## 14.17 Acceptance criteria

D4 requires shared lookup profile, cache revision semantics, and protected endpoint integration. Application acceptance requires current identity and membership independent of stale gateway hints.

## 14.18 Outstanding decisions

Retry, offline eligibility and approved ADR-010 membership cutover remain prerequisites. No tests or freeze.
