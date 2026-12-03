

# Scoped role catalogue and inheritance

## 14.1 Document identity

**Work package** Scoped role catalogue and inheritance · P2, P6

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/access-control/rbac/src/role.rs` · **Design path** `docs/design/components/rust/crates/platform/access-control/rbac/src/role.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `98e8021bfe10ab67a4e538429bf7c1c2bf4011dd` · **Review** complete

**Authority and responsible component** RBAC catalogue owns role graph validity and provenance. The RBAC facade owns the authorization answer.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

## 14.2 Purpose and scope

Own role identity, same-scope parent relationships and effective permission derivation. Refer to the RBAC crate contract for actor provenance and publication.

## 14.3 Existing implementation

`insert` validates name and patterns but writes the role and embedded parents immediately. `set_parents` checks existence and reachability, and `lineage` uses a stack with a linear visited collection. `effective_permissions` traverses by that order and assumes pattern validation holds. Deletion removes an ID directly.

## 14.4 Architectural design

Validate the draft graph before atomic publication. Use scope-specific keyed data with forward and reverse edges and validated permission-pattern objects. Stage create, replace and delete as distinct commands. Effective provenance uses stable shortest paths and records all explicit denies that apply.

## 14.5 Directory and file structure

Keep graph code in `role.rs`, declared pattern grammar in `permission.rs`, assignment lookup in `assignment.rs`, and decision/envelope in `store.rs`.

## 14.6 File-level specifications

Propose `apply(&self, change: RoleChange, expected: PolicyRevision, budget: &GraphBudget) -> Result<RoleSnapshot, RoleError>` and `lineage(&self, root: &RoleKey, budget: &GraphBudget) -> Result<Lineage, RoleError>`. Wrap keys in validated scope types and expose read-only views.

## 14.7 Behavioural contracts

Reject missing parents, cycles, duplicate IDs and parents, self-edges and scope changes. Check incoming lineage references and active assignment revisions before removal. A prepared mutation cannot publish when a later change has advanced its base revision. Compute deterministic BFS ancestry and separate grants and denies.

## 14.8 Data contracts

Store canonical keys, stable normalized name, typed patterns, parent set, built-in status, audit revision and identity provenance. Preserve case rules according to approved legacy namespace migration. Explanations list canonical role IDs with shortest depth and use visible names only.

## 14.9 Financial invariants

A role graph is authorization evidence. Storage and ledger policy still independently enforce scope, valid posting and revision checks.

## 14.10 Error handling

Return typed cycle, missing reference, stale revision, invalid/duplicate pattern, conflict and budget failure. Keep graph/policy publication atomic on error. Report offending reference to scoped administrators only.

## 14.11 Integration

Read assignment reverse dependencies using a coherent policy snapshot. Replace raw `RoleCatalogue` mutations in the facade after its API consumers are migrated. Publish the revision with the process authority's audit commit.

## 14.12 Migration

Compile legacy roles. Decode any accepted prefixed deny form once and retain explicit allow/deny semantics. Reject or track invalid historical edges without publishing them. Rehearse rollback with revocation history intact.

## 14.13 Security and privacy

No implicit cross-scope parent or caller-controlled built-in status. Role replacement and delegation use separate authorized operations. Keep compiled role snapshots immutable and redacted for non-admin users.

## 14.14 Resource management

Use indexed lookups and O(V+E) traversals within an explicit work budget. No arbitrary hierarchy depth. Deny on incomplete evaluation. Canonical comparators do not depend on insertion order.

## 14.15 Implementation sequence

Establish typed keys/patterns → validate and stage graph changes → implement lineage and effective projection → integrate atomic policy versions.

## 14.16 Verification

Plan `inherited_roles_must_share_scope`, `insert_preserves_acyclic_graph`, `lineage_has_stable_shortest_depth`, `referenced_role_cannot_be_deleted`, and property-generated DAGs with injected rejected edges.

## 14.17 Acceptance criteria

Acceptance requires no malformed snapshot to publish, stable explanation ordering and explicit deny dominance. D4 requires reconciled identity role migration, approved scoped changes and precise parser rules.

## 14.18 Outstanding decisions

Confirm namespace rules and handling of legacy mixed-format patterns. Freeze requires concurrent publication/revocation evidence. Tests have not been executed.
