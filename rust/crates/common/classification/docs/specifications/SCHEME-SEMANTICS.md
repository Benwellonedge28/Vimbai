# Classification scheme semantics

Status: proposed normative design; not source verification or approved API. Governing Common ownership and exact numerical specifications apply.

A concept reference is (scheme identity, edition, concept identity); codes are opaque strings, including leading zeros. Labels are presentation only. Typed hierarchical edges permit multiple parents but no cycles. Other relationship types need not be hierarchical. Local extensions require owner namespaces and must not overwrite standard definitions. Retirement preserves historical identity; succession may split or merge. Crosswalks carry source and target editions, relation type, scope and provenance; exact equivalence must be evidenced, never inferred from labels. One-to-many mappings return candidates rather than first-match selection. Accounting owns account classification decisions. Acceptance: leading zeros, diamond hierarchy, cycle, duplicate label, conflicting extension, split retirement, ambiguous mapping and offline historical lookup.


## Batch 67 — Reference lifecycle reconciliation

Crosswalks pin source and target editions; ambiguous mappings remain explicit.

See `assurance/REFERENCE-DATA-LIFECYCLE-QUALIFICATION.md` under Common for RD-01–12 and release gates.

## Batch 112 — Classification and crosswalk interface closure

Fresh repository evidence: `rust/crates/common/classification/CLASSIFICATION-DESIGN.md`, blob `b56c73111d55faf0e16dea4d5e64b85ee1e7723e`, pinned commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, opening 16,000 characters inspected. Historical consumer findings in that document refer to commit `c3c716a4e15742c6515d6124e49444ebec4bf312`; consumer source not freshly inspected. Preserve Accounting account roles and normal balances, Analytics metric semantics and domain-specific instrument and commodity meaning. The original standalone-crate proposal remains subject to collective root-module architecture approval.

### Individual contract refinements

| ID | Registered path | Proposed acceptance contract |
|---|---|---|
| FC-208 | `src/classification/codes/mod.rs` | Expose typed code validation only; no implicit integer coercion. |
| FC-209 | `src/classification/codes/validation.rs` | Validate scheme edition and lexical code; preserve leading zeros and case policy. |
| FC-210 | `src/classification/concepts/hierarchy.rs` | Validate directed acyclic broader/narrower edges; allow multiple parents; return cycle witness and bounded traversal failure. |
| FC-211 | `src/classification/concepts/mod.rs` | Expose concept identity and graph queries without domain consequences. |
| FC-212 | `src/classification/extensions/mod.rs` | Expose extension contracts without modifying published schemes. |
| FC-213 | `src/classification/extensions/namespaces.rs` | Require namespace authority and collision checks; extensions cannot impersonate official editions. |
| FC-214 | `src/classification/history/mod.rs` | Expose immutable edition history and explicit historical lookup. |
| FC-215 | `src/classification/history/retirement.rs` | Retirement preserves old identity; successor relations may be many-to-many and never silently rewrite history. |
| FC-216 | `src/classification/labels/localisation.rs` | Resolve labels by explicit locale edition; missing label is not missing concept; delegate linguistic fallback. |
| FC-217 | `src/classification/labels/mod.rs` | Expose label references, not canonical identity derived from display text. |
| FC-218 | `src/classification/mappings/crosswalk.rs` | Return directional typed exact/broader/narrower/related mappings with provenance; one-to-many remains ambiguous absent approved allocation policy. |
| FC-219 | `src/classification/mappings/mod.rs` | Expose mapping validation and lookup; no automatic transitive equivalence. |
| FC-220 | `src/classification/mod.rs` | Publish stable facade; no accounting, tax or security policy. |
| FC-221 | `src/classification/schemes/identity.rs` | Identity comprises namespace, scheme, edition and lexical code; same code across editions is not automatically equivalent. |
| FC-222 | `src/classification/schemes/mod.rs` | Expose scheme metadata and validation; no persistence or remote acquisition. |

### Crosswalk and failure contract

Mappings bind immutable source and target editions, direction, relation, evidence revision and validity. A split into two targets is not a monetary allocation. No inferred inverse or transitive exactness without explicit evidence. Distinguish missing, retired, ambiguous, invalid, unauthorized and resource-incomplete results. Historical selection uses effective time and recorded cutoff; offline missing editions remain unavailable. Security verifies authority; Storage persists snapshots; Internationalisation owns linguistic presentation; domains own consequences; Ledger Core commits records.

### Acceptance and reference verification

Executed 64 exhaustive directed graphs on three vertices: Kahn elimination compared with exhaustive topological permutation existence, all passed. This is a Python reference check, not Rust conformance. Pending vectors: leading-zero preservation; edition collision; diamond hierarchy; cycle witness; one-to-many mapping; missing translation; retired code historical replay; unauthorized extension; cutoff exclusion; bounded traversal failure. No new dependency edges or status promotions. All 187 incomplete contracts remain incomplete pending evidence.
