# Batch 111 — Jurisdiction and authority interface closure

## Evidence and limits
Fresh full source: `rust/crates/domains/taxation/src/rates.rs`, pinned commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, blob `e2312166f5f632813cfb632680fbef19cf6a16b9`. `default_rate` returns 20 for unknown tax types; `applicable` chooses first matching row; `flag_is_on` defaults malformed/missing to true; `covers` compares date prefixes with inclusive end; `split` rounds to two decimals; `percent_for` uses default table when absent. Preserve exact Money arithmetic and gross/net conservation, not silent defaults. No fresh jurisdiction Rust implementation inspected. These are design requirements, not legal conclusions or implemented fixes.

## Boundary
Jurisdiction owns scoped authority claims, territory relationships and applicability candidates. Taxation owns tax rules and rate choice; Standards owns adoption; Accounting owns recognition; Security verifies authority evidence; Storage persists immutable snapshots; Calendar owns date validation. No automatic legal precedence, geopolitical adjudication, tax rate invention or posting. Legacy inclusive date end must be converted explicitly to exclusive next day using Calendar; overflow or unknown convention fails. Missing active flag must not grant eligibility. Unknown jurisdiction is not global applicability. Multiple applicable authorities remain distinct until domain policy resolves them.

## Individual canonical contracts

### FC-193 — `src/jurisdiction/applicability/context.rs`

Return a sorted set of scoped candidate claims with reasons and unresolved evidence; overlapping authorities are not a precedence rule. Require subject, activity, territory, effective time and knowledge cutoff; missing required context is indeterminate.

### FC-195 — `src/jurisdiction/authority/instruments.rs`

Bind issuer identity, instrument revision, scope, source digest and effective/recorded intervals. Revocation is a new revision; authentication is external Security evidence, not inferred from a digest.

### FC-197 — `src/jurisdiction/compatibility/mapping.rs`

Resolve aliases by namespace, edition and effective time. Preserve leading zeros; ambiguous or missing mappings are typed outcomes, never a country fallback.

### FC-199 — `src/jurisdiction/identity/authority.rs`

Use shared identity semantics FC-053–058 as candidates, not a new ID generator. Rename retains ID; succession is a relationship, not identity equality.

### FC-203 — `src/jurisdiction/registry/validation.rs`

Validate all endpoints, unique revision bindings, interval order and containment acyclicity before publishing immutable snapshot. Distinct competing claims are valid data; contradictory same-revision bytes are conflict.

### FC-205 — `src/jurisdiction/territory/relationships.rs`

Distinguish containment, overlap, succession and claimed authority edges. Only strict containment must be acyclic at a common effective/knowledge slice; do not erase disputed claims.

### FC-206 — `src/jurisdiction/validity/bitemporal.rs`

Use validated Calendar dates and shared temporal primitives; half-open effective and recorded intervals with explicit open end. Select by both cutoffs; equal-ranked conflicting revisions are ambiguous, never input-order selected.

### FC-194 — `src/jurisdiction/applicability/mod.rs`

Expose only reviewed child contracts listed in the canonical register; no policy defaults, duplicate types, storage access or independent selection algorithm. Compile/export tests required.

### FC-196 — `src/jurisdiction/authority/mod.rs`

Expose only reviewed child contracts listed in the canonical register; no policy defaults, duplicate types, storage access or independent selection algorithm. Compile/export tests required.

### FC-198 — `src/jurisdiction/compatibility/mod.rs`

Expose only reviewed child contracts listed in the canonical register; no policy defaults, duplicate types, storage access or independent selection algorithm. Compile/export tests required.

### FC-200 — `src/jurisdiction/identity/mod.rs`

Expose only reviewed child contracts listed in the canonical register; no policy defaults, duplicate types, storage access or independent selection algorithm. Compile/export tests required.

### FC-201 — `src/jurisdiction/mod.rs`

Expose only reviewed child contracts listed in the canonical register; no policy defaults, duplicate types, storage access or independent selection algorithm. Compile/export tests required.

### FC-202 — `src/jurisdiction/registry/mod.rs`

Expose only reviewed child contracts listed in the canonical register; no policy defaults, duplicate types, storage access or independent selection algorithm. Compile/export tests required.

### FC-204 — `src/jurisdiction/territory/mod.rs`

Expose only reviewed child contracts listed in the canonical register; no policy defaults, duplicate types, storage access or independent selection algorithm. Compile/export tests required.

### FC-207 — `src/jurisdiction/validity/mod.rs`

Expose only reviewed child contracts listed in the canonical register; no policy defaults, duplicate types, storage access or independent selection algorithm. Compile/export tests required.

## Acceptance and evidence
144 synthetic reference assertions executed: all 24 permutations of four claims across six independently specified effective/knowledge queries. Cases cover overlap, correction at recorded boundary, exclusive effective end, future claim exclusion and empty result. This checks the reference filter only, not Rust, legal applicability, cryptographic verification or cycle detection. Additional required tests: invalid civil date; missing active flag; unknown alias; same-revision conflict; containment cycle at same slice; competing claims retained; missing offline edition; unauthorized issuer; inclusive-end migration overflow; no posting on indeterminate applicability. No new dependency edges admitted. All 187 incomplete contracts retain status pending qualification.
