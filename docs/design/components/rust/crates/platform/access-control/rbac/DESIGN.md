

# Role and permission authority

## 14.1 Document identity

**Work package** Role and permission authority · P2, P6

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/access-control/rbac` · **Design path** `docs/design/components/rust/crates/platform/access-control/rbac/DESIGN.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `3a6ed627b0b99c9f16b581811ecafc9681db24a5` · **Review** Production modules and manifest reviewed. Test cases inventoried by name and relevant assertions sampled.

**Authority and responsible component** RBAC crate. Tenancy selects the scope under ADR-010. Identity establishes the actor.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

## 14.2 Purpose and scope

Own the role catalogue, inheritance, scoped assignments and baseline permission explanation. Tenancy controls whether the actor may enter an organisation or Book. Durable authorization decisions and grant issuance are application composition responsibilities.

## 14.3 Existing implementation

The inspected production modules are `lib.rs`, `permission.rs`, `role.rs`, `assignment.rs`, and `store.rs`. The caller owns an in-memory `RbacStore`; role and assignment stores are public. The permission parser accepts any nonempty sides after the first colon. Role insertion can replace an ID and store parents without the cycle checks in `set_parents`. The latter resolves parents by ID, with no same-organisation requirement. Assignments check role existence and active duplicate triples, with no role-scope equality or unique assignment-ID guard. Lineage uses stack traversal. A leading deny marker is handled differently at validation and evaluation. API identity has its own stored role projection and the production API manifest has no direct RBAC dependency at this commit. Existing tests cover permissions, deny precedence, expiry and some cycles.

## 14.4 Architectural design

Compile an immutable scope-bound role snapshot before publishing it. Resolve the actor and scope through tenancy. Make role, assignment and inheritance mutations expected-revision operations. Use separate create and update semantics, same-scope relationships, typed identifiers and indexed lookups. Return explicit baseline Grant, Deny or NoGrant from verified policy data. Only the composed enforcement gate may issue a storage grant.

## 14.5 Directory and file structure

`permission.rs` owns parsing and pattern matching. `role.rs` owns catalogue and graph validity. `assignment.rs` owns assignment identity, actor audit and expiry. `store.rs` owns the in-memory facade and effective permission projection. `lib.rs` controls exports and `tests.rs` owns crate-level verification. Persist through the platform integration boundary and database contract.

## 14.6 File-level specifications

Proposed types include `RoleKey(scope, role_id)`, `AssignmentKey(scope, assignment_id)`, `RoleSnapshot(scope, revision, roles, assignments)` and `PermissionRequest`. Expose `evaluate(snapshot, subject, request, trusted_time, budget) -> Result<RoleDecision, RoleFailure>`. Keep permission and permission-pattern parsers distinct. Canonical grammar requires two nonempty registered identifiers, with a whole-segment wildcard allowed in patterns only. Import legacy deny markers into the explicit deny set through one compatibility decoder.

## 14.7 Behavioural contracts

Validate each add or replacement against the entire resulting scoped graph. Use a visited set and deterministic breadth-first traversal with stable parent key ordering for explanation. Explicit deny from any applicable active assignment or ancestor wins. Active validity is assignment start inclusive, expiry exclusive. Reject invalid clock, graph and missing references at snapshot load/use. Revoke by expected revision and publish security evidence atomically. Historical assignments remain auditable when live grants expire.

## 14.8 Data contracts

The deployment/organisation scope and standalone-Book policy scope are distinct. IDs and normalized uniqueness keys are scoped. Record actor, target principal, role, start, expiry or explicit unbounded metadata, revision and revocation event. Validate an assignment references a role in the identical scope. Carry snapshot revision and role evidence IDs with internal decisions.

## 14.9 Financial invariants

The crate has no ledger mutation. A posting capability requires precise action and scoped resource, then separate membership, ABAC, separation-of-duties, period and ledger checks. A compatibility permission listing is never the posting authority.

## 14.10 Error handling

Return malformed permission, missing reference, duplicate conflict, cyclic graph, stale revision, budget exceeded or indeterminate authority. At enforcement, indeterminate and NoGrant deny. Detailed role lineage is restricted to authorized audit/admin views.

## 14.11 Integration

Tenancy and current identity role projection remain migration inputs. Compare current and proposed decisions in an isolated evaluator and resolve differences before enabling enforcement. Re-evaluate authorization revisions within financial commit fencing. Runtime caches may hold immutable snapshots keyed by scope/revision with eviction and observable freshness.

## 14.12 Migration

Stage legacy role graph and assignments, normalize deny markers and reject malformed or cross-scope references. Do not copy roles from an arbitrary different organisation or silently replace colliding IDs. Compare permissions for valid fixtures, record any loss of legacy permissions for approval and roll back by policy generation with revocation continuity.

## 14.13 Security and privacy

Privileged updates require distinct permissions and audit. Prevent definition, membership and role-assignment abuse from granting a caller rights they may not delegate. Owner protection remains the tenancy authority. UI receives bounded explanations filtered by actor permission.

## 14.14 Resource management

Use indexed roles/assignments and linear graph validation in vertices plus edges. Bound evaluation by deployment work, graph load and response budgets with typed exhaustion. No fixed hierarchy depth. Preserve explicit expiry policy and assess legacy zero timestamp sentinel at import.

## 14.15 Implementation sequence

Tighten parsing and immutable policy vocabulary → validate graphs/assignments → implement revisioned evaluator → add persisted composition and shadow evaluation → enable route enforcement after policy reconciliation.

## 14.16 Verification

Plan `role_create_validates_inherited_graph`, `a_role_cannot_inherit_from_another_scope`, `assignment_id_collision_cannot_overwrite`, `revocation_advances_policy_revision`, `explanations_use_stable_shortest_path` and `deny_marker_canonicalizes_without_panic`. Property-test deny precedence, lineage in generated DAGs and expiration boundaries. Fuzz legacy import and permission parsing using safe bounded workers.

## 14.17 Acceptance criteria

D4 requires approved operation/permission registry, revisioned snapshot model, deployment scope policy and an agreed mapping from legacy roles. Acceptance requires complete negative-case isolation and shadow evidence for all migrated capabilities. Release requires direct and gateway enforcement parity with current revisions.

## 14.18 Outstanding decisions

Required decisions include legacy permission namespace mapping, grant delegation policy and migration for roles entering an organisation from a standalone Book. Existing RBAC tests were inventoried, and no execution is claimed. Security and resilience freezes require concurrent revocation and offline expiry evidence.
