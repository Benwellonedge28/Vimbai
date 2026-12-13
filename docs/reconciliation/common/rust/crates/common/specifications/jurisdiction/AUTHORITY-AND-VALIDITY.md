# Authority and validity

Status: proposed normative design; not source verification or approved API. Governing Common ownership and exact numerical specifications apply.

Authority and territory identities are separate opaque references. A territorial relationship is a typed edge with provenance, effective interval and recorded interval; overlapping claims are retained, not resolved by insertion order. Containment must be acyclic. An instrument reference binds issuer, edition, scope and source; it does not establish enforceability. Query effective date t and knowledge date k independently using half-open intervals. A later correction cannot appear in an earlier as-known result. Missing coverage is unresolved, not a default country. Compliance and Taxation decide applicability using qualified evidence; Common never issues legal conclusions. Offline snapshots are immutable and versioned. Acceptance: overlapping claims, renamed authority, repealed instrument, reused code, retrospective correction, dangling reference and containment cycle.


## Batch 67 — Reference lifecycle reconciliation

Authority claims retain competing sources and dated applicability; precedence policy is explicit and versioned.

See `assurance/REFERENCE-DATA-LIFECYCLE-QUALIFICATION.md` under Common for RD-01–12 and release gates.


## Batch 111 — Jurisdiction authority refinement

Fresh full source: `rust/crates/domains/taxation/src/rates.rs`, pinned commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, blob `e2312166f5f632813cfb632680fbef19cf6a16b9`. `default_rate` returns 20 for unknown tax types; `applicable` chooses first matching row; `flag_is_on` defaults malformed/missing to true; `covers` compares date prefixes with inclusive end; `split` rounds to two decimals; `percent_for` uses default table when absent. Preserve exact Money arithmetic and gross/net conservation, not silent defaults. No fresh jurisdiction Rust implementation inspected. These are design requirements, not legal conclusions or implemented fixes.

## Boundary
Jurisdiction owns scoped authority claims, territory relationships and applicability candidates. Taxation owns tax rules and rate choice; Standards owns adoption; Accounting owns recognition; Security verifies authority evidence; Storage persists immutable snapshots; Calendar owns date validation. No automatic legal precedence, geopolitical adjudication, tax rate invention or posting. Legacy inclusive date end must be converted explicitly to exclusive next day using Calendar; overflow or unknown convention fails. Missing active flag must not grant eligibility. Unknown jurisdiction is not global applicability. Multiple applicable authorities remain distinct until domain policy resolves them.


- FC-193: Return a sorted set of scoped candidate claims with reasons and unresolved evidence; overlapping authorities are not a precedence rule. Require subject, activity, territory, effective time and knowledge cutoff; missing required context is indeterminate.
- FC-194: Expose only reviewed child contracts listed in the canonical register; no policy defaults, duplicate types, storage access or independent selection algorithm. Compile/export tests required.
- FC-195: Bind issuer identity, instrument revision, scope, source digest and effective/recorded intervals. Revocation is a new revision; authentication is external Security evidence, not inferred from a digest.
- FC-196: Expose only reviewed child contracts listed in the canonical register; no policy defaults, duplicate types, storage access or independent selection algorithm. Compile/export tests required.
- FC-197: Resolve aliases by namespace, edition and effective time. Preserve leading zeros; ambiguous or missing mappings are typed outcomes, never a country fallback.
- FC-198: Expose only reviewed child contracts listed in the canonical register; no policy defaults, duplicate types, storage access or independent selection algorithm. Compile/export tests required.
- FC-199: Use shared identity semantics FC-053–058 as candidates, not a new ID generator. Rename retains ID; succession is a relationship, not identity equality.
- FC-200: Expose only reviewed child contracts listed in the canonical register; no policy defaults, duplicate types, storage access or independent selection algorithm. Compile/export tests required.
- FC-201: Expose only reviewed child contracts listed in the canonical register; no policy defaults, duplicate types, storage access or independent selection algorithm. Compile/export tests required.
- FC-202: Expose only reviewed child contracts listed in the canonical register; no policy defaults, duplicate types, storage access or independent selection algorithm. Compile/export tests required.
- FC-203: Validate all endpoints, unique revision bindings, interval order and containment acyclicity before publishing immutable snapshot. Distinct competing claims are valid data; contradictory same-revision bytes are conflict.
- FC-204: Expose only reviewed child contracts listed in the canonical register; no policy defaults, duplicate types, storage access or independent selection algorithm. Compile/export tests required.
- FC-205: Distinguish containment, overlap, succession and claimed authority edges. Only strict containment must be acyclic at a common effective/knowledge slice; do not erase disputed claims.
- FC-206: Use validated Calendar dates and shared temporal primitives; half-open effective and recorded intervals with explicit open end. Select by both cutoffs; equal-ranked conflicting revisions are ambiguous, never input-order selected.
- FC-207: Expose only reviewed child contracts listed in the canonical register; no policy defaults, duplicate types, storage access or independent selection algorithm. Compile/export tests required.

See `assurance/JURISDICTION-AUTHORITY-INTERFACE-CLOSURE.md`. 144 synthetic assertions passed; no Rust tests, no new edges, no D4 promotion.
