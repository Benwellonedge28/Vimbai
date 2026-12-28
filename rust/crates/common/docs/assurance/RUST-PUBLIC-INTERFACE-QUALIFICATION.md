# Rust public interface qualification — Batch 64

Proposed signatures below are design sketches, not verified exports. Batch 63 source evidence is reused. Existing root Money and MoneyError reexports remain authoritative. No new Cargo feature or dependency is asserted to exist.

| Responsibility | Proposed Rust interface | Qualification |
|---|---|---|
| Exact parsing | `Money::parse(&str) -> Result<Money, MoneyError>` (existing) | Preserve exact decimal text; add budgeted strict entry point |
| Strict division | `divide_checked(&Money, &Money, &DivisionPolicy) -> Result<Money, ArithmeticError>` | Reject zero; explicit precision and rounding; exact rational alternative |
| Allocation | `allocate_checked(&Money, &[WeightedShare], &AllocationPolicy, &WorkBudget) -> Result<AllocationResult, AllocationError>` | See allocation correction |
| Digest | `hash::sha256_hex(&[u8]) -> String` (existing) | Historical lowercase digest compatibility |
| Streaming digest | `trait DigestStream { fn update(&mut self, bytes: &[u8]) -> Result<(), DigestError>; fn finish(self) -> Result<DigestValue, DigestError>; }` | Chunk equivalence; no authentication claim |
| Clock | `trait Clock { fn now(&self) -> Result<Instant, ClockError>; }` | Injected clock; no ledger ordering authority |
| Reference lookup | `trait ReferenceLookup<K> { type Value; type Error; fn lookup(&self, key: &K, context: &ReferenceContext) -> Result<Self::Value, Self::Error>; }` | Versioned context; missing is not default |

Type names not observed in source are provisional. Keep public signatures independent of domain/store/runtime concrete types. Use associated types only where provider variability is needed; prefer concrete canonical value types for financial interoperability. Generic bounds must express actual operations, not blanket Send/Sync or serialization requirements. Reexports preserve type identity, not wrapper copies.

## Feature qualification
Proposed test matrix: default build; no-default-features if supported; each declared feature individually; compatible combinations; all-features only if mutually compatible; supported mobile/desktop/server targets. Obtain actual manifest and resolved metadata before naming feature flags. No assumption of no_std support. Serialization, provider adapters and test utilities must not change monetary semantics. Reject feature-dependent type identity and duplicate authoritative implementations.

## Dependency admission
Each PB binding requires exact symbol, provider path, visibility, consumer import, feature predicate, edge kind and compiled evidence. Facades are assembly edges; specifications and fixtures are not production imports. No new graph edges admitted in this batch. Re-run SCC analysis on qualified compile edges and separately on initialization edges; preserve Batch 61 provisional graph as historical evidence.

## Binding review register

### PB-001 — FC-042 → FC-001
- Provider: `src/numeric/decimal/representation.rs`.
- Semantic contract: Integer coefficient and scale → Validated decimal.
- Disposition: symbol-level qualification required; do not infer function name from path.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-002 — FC-043 → FC-058
- Provider: `src/primitives/versions/representation.rs`.
- Semantic contract: Validated version components → Typed version.
- Disposition: symbol-level qualification required; do not infer function name from path.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-003 — FC-069 → FC-004
- Provider: `src/numeric/decimal/arithmetic.rs`.
- Semantic contract: Decimals and operation → Exact decimal or rational result.
- Disposition: symbol-level qualification required; do not infer function name from path.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-004 — FC-073 → FC-138
- Provider: `src/primitives/sequences/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-005 — FC-077 → FC-001
- Provider: `src/numeric/decimal/representation.rs`.
- Semantic contract: Integer coefficient and scale → Validated decimal.
- Disposition: symbol-level qualification required; do not infer function name from path.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-006 — FC-080 → FC-075
- Provider: `src/temporal/civil_date.rs`.
- Semantic contract: Calendar-tagged date components → Civil date.
- Disposition: symbol-level qualification required; do not infer function name from path.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-007 — FC-081 → FC-077
- Provider: `src/temporal/duration.rs`.
- Semantic contract: Integer or exact decimal magnitude and unit → Duration.
- Disposition: symbol-level qualification required; do not infer function name from path.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-008 — FC-144 → FC-141
- Provider: `src/temporal/clocks/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-009 — FC-145 → FC-167
- Provider: `src/currency/mod.rs`.
- Semantic contract: Qualified child declarations: src/currency/compatibility/mod.rs, src/currency/conversion/mod.rs, src/currency/denomination/mod.rs, src/currency/identity/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-010 — FC-146 → FC-167
- Provider: `src/currency/mod.rs`.
- Semantic contract: Qualified child declarations: src/currency/compatibility/mod.rs, src/currency/conversion/mod.rs, src/currency/denomination/mod.rs, src/currency/identity/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-011 — FC-147 → FC-142
- Provider: `src/temporal/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-012 — FC-147 → FC-190
- Provider: `src/calendar/mod.rs`.
- Semantic contract: Qualified child declarations: src/calendar/business/mod.rs, src/calendar/civil/mod.rs, src/calendar/compatibility/mod.rs, src/calendar/day_count/mod.rs, src/calendar/intervals/mod.rs, src/calendar/temporal/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-013 — FC-149 → FC-167
- Provider: `src/currency/mod.rs`.
- Semantic contract: Qualified child declarations: src/currency/compatibility/mod.rs, src/currency/conversion/mod.rs, src/currency/denomination/mod.rs, src/currency/identity/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-014 — FC-149 → FC-125
- Provider: `src/monetary/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-015 — FC-150 → FC-115
- Provider: `src/cryptography/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-016 — FC-151 → FC-135
- Provider: `src/primitives/identifiers/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-017 — FC-152 → FC-136
- Provider: `src/primitives/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-018 — FC-154 → FC-118
- Provider: `src/encoding/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-019 — FC-154 → FC-143
- Provider: `src/validation/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-020 — FC-160 → FC-130
- Provider: `src/numeric/fractions/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-021 — FC-161 → FC-130
- Provider: `src/numeric/fractions/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-022 — FC-162 → FC-134
- Provider: `src/numeric/rounding/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-023 — FC-162 → FC-124
- Provider: `src/monetary/conversion/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-024 — FC-164 → FC-130
- Provider: `src/numeric/fractions/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-025 — FC-166 → FC-135
- Provider: `src/primitives/identifiers/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-026 — FC-166 → FC-142
- Provider: `src/temporal/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-027 — FC-168 → FC-130
- Provider: `src/numeric/fractions/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-028 — FC-169 → FC-130
- Provider: `src/numeric/fractions/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-029 — FC-170 → FC-130
- Provider: `src/numeric/fractions/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-030 — FC-172 → FC-131
- Provider: `src/numeric/integer/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-031 — FC-172 → FC-136
- Provider: `src/primitives/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-032 — FC-175 → FC-135
- Provider: `src/primitives/identifiers/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-033 — FC-180 → FC-135
- Provider: `src/primitives/identifiers/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-034 — FC-180 → FC-142
- Provider: `src/temporal/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-035 — FC-186 → FC-130
- Provider: `src/numeric/fractions/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-036 — FC-199 → FC-135
- Provider: `src/primitives/identifiers/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-037 — FC-205 → FC-135
- Provider: `src/primitives/identifiers/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-038 — FC-206 → FC-142
- Provider: `src/temporal/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-039 — FC-221 → FC-135
- Provider: `src/primitives/identifiers/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-040 — FC-221 → FC-140
- Provider: `src/primitives/versions/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-041 — FC-226 → FC-142
- Provider: `src/temporal/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-042 — FC-227 → FC-135
- Provider: `src/primitives/identifiers/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-043 — FC-241 → FC-166
- Provider: `src/currency/identity/registry.rs`.
- Semantic contract: Opaque ID or alias, effective date, edition and provenance → Unique identity or explicit unresolved result.
- Disposition: symbol-level qualification required; do not infer function name from path.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-044 — FC-243 → FC-183
- Provider: `src/calendar/civil/validation.rs`.
- Semantic contract: Calendar system and year/month/day → Validated date.
- Disposition: symbol-level qualification required; do not infer function name from path.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-045 — FC-244 → FC-135
- Provider: `src/primitives/identifiers/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-046 — FC-247 → FC-134
- Provider: `src/numeric/rounding/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-047 — FC-249 → FC-002
- Provider: `src/numeric/decimal/parsing.rs`.
- Semantic contract: Text and explicit grammar version → Exact decimal.
- Disposition: symbol-level qualification required; do not infer function name from path.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-048 — FC-254 → FC-135
- Provider: `src/primitives/identifiers/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-049 — FC-254 → FC-142
- Provider: `src/temporal/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-050 — FC-256 → FC-176
- Provider: `src/units/mod.rs`.
- Semantic contract: Qualified child declarations: src/units/conversion/mod.rs, src/units/dimensions/mod.rs, src/units/identity/mod.rs, src/units/quantities/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-051 — FC-260 → FC-135
- Provider: `src/primitives/identifiers/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-052 — FC-264 → FC-176
- Provider: `src/units/mod.rs`.
- Semantic contract: Qualified child declarations: src/units/conversion/mod.rs, src/units/dimensions/mod.rs, src/units/identity/mod.rs, src/units/quantities/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-053 — FC-266 → FC-176
- Provider: `src/units/mod.rs`.
- Semantic contract: Qualified child declarations: src/units/conversion/mod.rs, src/units/dimensions/mod.rs, src/units/identity/mod.rs, src/units/quantities/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-054 — FC-266 → FC-132
- Provider: `src/numeric/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-055 — FC-271 → FC-115
- Provider: `src/cryptography/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-056 — FC-273 → FC-135
- Provider: `src/primitives/identifiers/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-057 — FC-273 → FC-140
- Provider: `src/primitives/versions/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-058 — FC-275 → FC-125
- Provider: `src/monetary/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-059 — FC-275 → FC-176
- Provider: `src/units/mod.rs`.
- Semantic contract: Qualified child declarations: src/units/conversion/mod.rs, src/units/dimensions/mod.rs, src/units/identity/mod.rs, src/units/quantities/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-060 — FC-279 → FC-190
- Provider: `src/calendar/mod.rs`.
- Semantic contract: Qualified child declarations: src/calendar/business/mod.rs, src/calendar/civil/mod.rs, src/calendar/compatibility/mod.rs, src/calendar/day_count/mod.rs, src/calendar/intervals/mod.rs, src/calendar/temporal/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-061 — FC-280 → FC-220
- Provider: `src/classification/mod.rs`.
- Semantic contract: Qualified child declarations: src/classification/codes/mod.rs, src/classification/concepts/mod.rs, src/classification/extensions/mod.rs, src/classification/history/mod.rs, src/classification/labels/mod.rs, src/classification/mappings/mod.rs, src/classification/schemes/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-062 — FC-285 → FC-135
- Provider: `src/primitives/identifiers/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-063 — FC-287 → FC-274
- Provider: `src/contracts/mod.rs`.
- Semantic contract: Qualified child declarations: src/contracts/amendments/mod.rs, src/contracts/evidence/mod.rs, src/contracts/identity/mod.rs, src/contracts/terms/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-064 — FC-287 → FC-190
- Provider: `src/calendar/mod.rs`.
- Semantic contract: Qualified child declarations: src/calendar/business/mod.rs, src/calendar/civil/mod.rs, src/calendar/compatibility/mod.rs, src/calendar/day_count/mod.rs, src/calendar/intervals/mod.rs, src/calendar/temporal/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-065 — FC-287 → FC-125
- Provider: `src/monetary/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-066 — FC-288 → FC-274
- Provider: `src/contracts/mod.rs`.
- Semantic contract: Qualified child declarations: src/contracts/amendments/mod.rs, src/contracts/evidence/mod.rs, src/contracts/identity/mod.rs, src/contracts/terms/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-067 — FC-289 → FC-274
- Provider: `src/contracts/mod.rs`.
- Semantic contract: Qualified child declarations: src/contracts/amendments/mod.rs, src/contracts/evidence/mod.rs, src/contracts/identity/mod.rs, src/contracts/terms/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-068 — FC-289 → FC-125
- Provider: `src/monetary/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-069 — FC-290 → FC-274
- Provider: `src/contracts/mod.rs`.
- Semantic contract: Qualified child declarations: src/contracts/amendments/mod.rs, src/contracts/evidence/mod.rs, src/contracts/identity/mod.rs, src/contracts/terms/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-070 — FC-290 → FC-190
- Provider: `src/calendar/mod.rs`.
- Semantic contract: Qualified child declarations: src/calendar/business/mod.rs, src/calendar/civil/mod.rs, src/calendar/compatibility/mod.rs, src/calendar/day_count/mod.rs, src/calendar/intervals/mod.rs, src/calendar/temporal/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-071 — FC-291 → FC-274
- Provider: `src/contracts/mod.rs`.
- Semantic contract: Qualified child declarations: src/contracts/amendments/mod.rs, src/contracts/evidence/mod.rs, src/contracts/identity/mod.rs, src/contracts/terms/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-072 — FC-291 → FC-132
- Provider: `src/numeric/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-073 — FC-292 → FC-274
- Provider: `src/contracts/mod.rs`.
- Semantic contract: Qualified child declarations: src/contracts/amendments/mod.rs, src/contracts/evidence/mod.rs, src/contracts/identity/mod.rs, src/contracts/terms/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-074 — FC-297 → FC-115
- Provider: `src/cryptography/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-075 — FC-299 → FC-176
- Provider: `src/units/mod.rs`.
- Semantic contract: Qualified child declarations: src/units/conversion/mod.rs, src/units/dimensions/mod.rs, src/units/identity/mod.rs, src/units/quantities/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-076 — FC-301 → FC-135
- Provider: `src/primitives/identifiers/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-077 — FC-305 → FC-220
- Provider: `src/classification/mod.rs`.
- Semantic contract: Qualified child declarations: src/classification/codes/mod.rs, src/classification/concepts/mod.rs, src/classification/extensions/mod.rs, src/classification/history/mod.rs, src/classification/labels/mod.rs, src/classification/mappings/mod.rs, src/classification/schemes/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-078 — FC-308 → FC-142
- Provider: `src/temporal/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-079 — FC-310 → FC-190
- Provider: `src/calendar/mod.rs`.
- Semantic contract: Qualified child declarations: src/calendar/business/mod.rs, src/calendar/civil/mod.rs, src/calendar/compatibility/mod.rs, src/calendar/day_count/mod.rs, src/calendar/intervals/mod.rs, src/calendar/temporal/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-080 — FC-310 → FC-125
- Provider: `src/monetary/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-081 — FC-311 → FC-021
- Provider: `src/numeric/approximation/interpolation.rs`.
- Semantic contract: Ordered knots, query and method → Exact or bounded result.
- Disposition: symbol-level qualification required; do not infer function name from path.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-082 — FC-314 → FC-190
- Provider: `src/calendar/mod.rs`.
- Semantic contract: Qualified child declarations: src/calendar/business/mod.rs, src/calendar/civil/mod.rs, src/calendar/compatibility/mod.rs, src/calendar/day_count/mod.rs, src/calendar/intervals/mod.rs, src/calendar/temporal/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-083 — FC-314 → FC-132
- Provider: `src/numeric/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-084 — FC-317 → FC-134
- Provider: `src/numeric/rounding/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-085 — FC-317 → FC-124
- Provider: `src/monetary/conversion/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-086 — FC-318 → FC-190
- Provider: `src/calendar/mod.rs`.
- Semantic contract: Qualified child declarations: src/calendar/business/mod.rs, src/calendar/civil/mod.rs, src/calendar/compatibility/mod.rs, src/calendar/day_count/mod.rs, src/calendar/intervals/mod.rs, src/calendar/temporal/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-087 — FC-318 → FC-125
- Provider: `src/monetary/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-088 — FC-320 → FC-128
- Provider: `src/numeric/approximation/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-089 — FC-322 → FC-022
- Provider: `src/numeric/approximation/solvers.rs`.
- Semantic contract: Function contract, bracket, tolerance and budget → Root enclosure or failure.
- Disposition: symbol-level qualification required; do not infer function name from path.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-090 — FC-324 → FC-023
- Provider: `src/numeric/approximation/transcendental.rs`.
- Semantic contract: Exact argument, function and precision context → Certified approximation.
- Disposition: symbol-level qualification required; do not infer function name from path.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-091 — FC-327 → FC-111
- Provider: `src/accumulation/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-092 — FC-329 → FC-008
- Provider: `src/numeric/fractions/rational.rs`.
- Semantic contract: Numerator and denominator → Normalized rational.
- Disposition: symbol-level qualification required; do not infer function name from path.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-093 — FC-329 → FC-111
- Provider: `src/accumulation/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-094 — FC-330 → FC-128
- Provider: `src/numeric/approximation/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-095 — FC-331 → FC-008
- Provider: `src/numeric/fractions/rational.rs`.
- Semantic contract: Numerator and denominator → Normalized rational.
- Disposition: symbol-level qualification required; do not infer function name from path.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-096 — FC-334 → FC-022
- Provider: `src/numeric/approximation/solvers.rs`.
- Semantic contract: Function contract, bracket, tolerance and budget → Root enclosure or failure.
- Disposition: symbol-level qualification required; do not infer function name from path.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-097 — FC-336 → FC-190
- Provider: `src/calendar/mod.rs`.
- Semantic contract: Qualified child declarations: src/calendar/business/mod.rs, src/calendar/civil/mod.rs, src/calendar/compatibility/mod.rs, src/calendar/day_count/mod.rs, src/calendar/intervals/mod.rs, src/calendar/temporal/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-098 — FC-339 → FC-008
- Provider: `src/numeric/fractions/rational.rs`.
- Semantic contract: Numerator and denominator → Normalized rational.
- Disposition: symbol-level qualification required; do not infer function name from path.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-099 — FC-341 → FC-021
- Provider: `src/numeric/approximation/interpolation.rs`.
- Semantic contract: Ordered knots, query and method → Exact or bounded result.
- Disposition: symbol-level qualification required; do not infer function name from path.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-100 — FC-343 → FC-131
- Provider: `src/numeric/integer/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-101 — FC-344 → FC-128
- Provider: `src/numeric/approximation/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-102 — FC-348 → FC-140
- Provider: `src/primitives/versions/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-103 — FC-348 → FC-190
- Provider: `src/calendar/mod.rs`.
- Semantic contract: Qualified child declarations: src/calendar/business/mod.rs, src/calendar/civil/mod.rs, src/calendar/compatibility/mod.rs, src/calendar/day_count/mod.rs, src/calendar/intervals/mod.rs, src/calendar/temporal/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-104 — FC-350 → FC-274
- Provider: `src/contracts/mod.rs`.
- Semantic contract: Qualified child declarations: src/contracts/amendments/mod.rs, src/contracts/evidence/mod.rs, src/contracts/identity/mod.rs, src/contracts/terms/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-105 — FC-350 → FC-125
- Provider: `src/monetary/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-106 — FC-352 → FC-337
- Provider: `src/statistics/mod.rs`.
- Semantic contract: Qualified child declarations: src/statistics/aggregation/mod.rs, src/statistics/descriptive/mod.rs, src/statistics/distributions/mod.rs, src/statistics/estimation/mod.rs, src/statistics/forecasting/mod.rs, src/statistics/probability/mod.rs, src/statistics/ranking/mod.rs, src/statistics/sampling/mod.rs, src/statistics/uncertainty/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-107 — FC-362 → FC-190
- Provider: `src/calendar/mod.rs`.
- Semantic contract: Qualified child declarations: src/calendar/business/mod.rs, src/calendar/civil/mod.rs, src/calendar/compatibility/mod.rs, src/calendar/day_count/mod.rs, src/calendar/intervals/mod.rs, src/calendar/temporal/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-108 — FC-366 → FC-118
- Provider: `src/encoding/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-109 — FC-366 → FC-113
- Provider: `src/cryptography/digest/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-110 — FC-367 → FC-167
- Provider: `src/currency/mod.rs`.
- Semantic contract: Qualified child declarations: src/currency/compatibility/mod.rs, src/currency/conversion/mod.rs, src/currency/denomination/mod.rs, src/currency/identity/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-111 — FC-370 → FC-135
- Provider: `src/primitives/identifiers/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-112 — FC-370 → FC-286
- Provider: `src/financial_instruments/mod.rs`.
- Semantic contract: Qualified child declarations: src/financial_instruments/classification/mod.rs, src/financial_instruments/history/mod.rs, src/financial_instruments/identity/mod.rs, src/financial_instruments/terms/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-113 — FC-372 → FC-142
- Provider: `src/temporal/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-114 — FC-372 → FC-190
- Provider: `src/calendar/mod.rs`.
- Semantic contract: Qualified child declarations: src/calendar/business/mod.rs, src/calendar/civil/mod.rs, src/calendar/compatibility/mod.rs, src/calendar/day_count/mod.rs, src/calendar/intervals/mod.rs, src/calendar/temporal/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-115 — FC-376 → FC-167
- Provider: `src/currency/mod.rs`.
- Semantic contract: Qualified child declarations: src/currency/compatibility/mod.rs, src/currency/conversion/mod.rs, src/currency/denomination/mod.rs, src/currency/identity/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-116 — FC-376 → FC-176
- Provider: `src/units/mod.rs`.
- Semantic contract: Qualified child declarations: src/units/conversion/mod.rs, src/units/dimensions/mod.rs, src/units/identity/mod.rs, src/units/quantities/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-117 — FC-376 → FC-132
- Provider: `src/numeric/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-118 — FC-381 → FC-125
- Provider: `src/monetary/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-119 — FC-381 → FC-176
- Provider: `src/units/mod.rs`.
- Semantic contract: Qualified child declarations: src/units/conversion/mod.rs, src/units/dimensions/mod.rs, src/units/identity/mod.rs, src/units/quantities/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-120 — FC-383 → FC-369
- Provider: `src/market_data/mod.rs`.
- Semantic contract: Qualified child declarations: src/market_data/curves/mod.rs, src/market_data/datasets/mod.rs, src/market_data/exchange_rates/mod.rs, src/market_data/observations/mod.rs, src/market_data/quality/mod.rs, src/market_data/quotes/mod.rs, src/market_data/selection/mod.rs, src/market_data/series/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-121 — FC-386 → FC-118
- Provider: `src/encoding/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-122 — FC-387 → FC-369
- Provider: `src/market_data/mod.rs`.
- Semantic contract: Qualified child declarations: src/market_data/curves/mod.rs, src/market_data/datasets/mod.rs, src/market_data/exchange_rates/mod.rs, src/market_data/observations/mod.rs, src/market_data/quality/mod.rs, src/market_data/quotes/mod.rs, src/market_data/selection/mod.rs, src/market_data/series/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-123 — FC-387 → FC-167
- Provider: `src/currency/mod.rs`.
- Semantic contract: Qualified child declarations: src/currency/compatibility/mod.rs, src/currency/conversion/mod.rs, src/currency/denomination/mod.rs, src/currency/identity/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-124 — FC-387 → FC-176
- Provider: `src/units/mod.rs`.
- Semantic contract: Qualified child declarations: src/units/conversion/mod.rs, src/units/dimensions/mod.rs, src/units/identity/mod.rs, src/units/quantities/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-125 — FC-387 → FC-190
- Provider: `src/calendar/mod.rs`.
- Semantic contract: Qualified child declarations: src/calendar/business/mod.rs, src/calendar/civil/mod.rs, src/calendar/compatibility/mod.rs, src/calendar/day_count/mod.rs, src/calendar/intervals/mod.rs, src/calendar/temporal/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-126 — FC-389 → FC-229
- Provider: `src/standards/mod.rs`.
- Semantic contract: Qualified child declarations: src/standards/adoption/mod.rs, src/standards/editions/mod.rs, src/standards/identity/mod.rs, src/standards/policy/mod.rs, src/standards/provisions/mod.rs, src/standards/registry/mod.rs, src/standards/relationships/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-127 — FC-391 → FC-229
- Provider: `src/standards/mod.rs`.
- Semantic contract: Qualified child declarations: src/standards/adoption/mod.rs, src/standards/editions/mod.rs, src/standards/identity/mod.rs, src/standards/policy/mod.rs, src/standards/provisions/mod.rs, src/standards/registry/mod.rs, src/standards/relationships/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-128 — FC-393 → FC-135
- Provider: `src/primitives/identifiers/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-129 — FC-393 → FC-140
- Provider: `src/primitives/versions/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-130 — FC-393 → FC-229
- Provider: `src/standards/mod.rs`.
- Semantic contract: Qualified child declarations: src/standards/adoption/mod.rs, src/standards/editions/mod.rs, src/standards/identity/mod.rs, src/standards/policy/mod.rs, src/standards/provisions/mod.rs, src/standards/registry/mod.rs, src/standards/relationships/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-131 — FC-396 → FC-286
- Provider: `src/financial_instruments/mod.rs`.
- Semantic contract: Qualified child declarations: src/financial_instruments/classification/mod.rs, src/financial_instruments/history/mod.rs, src/financial_instruments/identity/mod.rs, src/financial_instruments/terms/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-132 — FC-396 → FC-337
- Provider: `src/statistics/mod.rs`.
- Semantic contract: Qualified child declarations: src/statistics/aggregation/mod.rs, src/statistics/descriptive/mod.rs, src/statistics/distributions/mod.rs, src/statistics/estimation/mod.rs, src/statistics/forecasting/mod.rs, src/statistics/probability/mod.rs, src/statistics/ranking/mod.rs, src/statistics/sampling/mod.rs, src/statistics/uncertainty/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-133 — FC-398 → FC-125
- Provider: `src/monetary/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-134 — FC-398 → FC-134
- Provider: `src/numeric/rounding/mod.rs`.
- Semantic contract: Child interfaces and approved export register → One module namespace with qualified reexports.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

### PB-135 — FC-400 → FC-337
- Provider: `src/statistics/mod.rs`.
- Semantic contract: Qualified child declarations: src/statistics/aggregation/mod.rs, src/statistics/descriptive/mod.rs, src/statistics/distributions/mod.rs, src/statistics/estimation/mod.rs, src/statistics/forecasting/mod.rs, src/statistics/probability/mod.rs, src/statistics/ranking/mod.rs, src/statistics/sampling/mod.rs, src/statistics/uncertainty/mod.rs → Reviewed module namespace.
- Disposition: assembly only; review direct child exports.
- Required evidence: exported signature, type identity, feature predicate and consumer compilation. Pending.

## Batch 124 — Individual interface signatures: numerical and monetary core

Scope: FC-001–041 only. Source evidence reused from Batch 122 money.rs and Batch 123 document_money.rs at pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3. No fresh repository fetch or Rust compilation. All signatures below are proposed except the existing Money::parse signature. Names are not verified exports. Preserve root Money identity; SignedAmount must be an alias or validated view, not another arithmetic engine. BigInt is a provisional integer abstraction, not an approved dependency. Ratio and Percentage must specify units and conversion exactly. WorkBudget is caller-owned, monotonically consumed, and must cover coefficient sizes, allocation and intermediate work; no partial authoritative result on exhaustion. Borrowed inputs do not escape calls; outputs own their data. Error enums must distinguish invalid input, zero denominator, currency mismatch, unsupported policy, inexactness and resource exhaustion. No implicit f64 monetary conversion. Comparison may require budget qualification for large scales; the proposed compare_money signature must be revisited if its implementation cannot bound work. Quantized results carry residual and policy identity. DivisionEvidence must distinguish exact rational from explicitly rounded output. Allocation uses stable unique recipient identities and exact integer quotas, no residual loop proportional to amount. Existing unbudgeted Money::parse is compatibility only; strict callers use parse_money_exact. No new edges admitted; all existing prerequisite statuses retained.

| Contract | Canonical path | Proposed signature |
|---|---|---|
| FC-001 | `src/numeric/decimal/representation.rs` | `Decimal::from_parts(coefficient: BigInt, scale: Scale, budget: &mut WorkBudget) -> Result<Decimal, NumericError>` |
| FC-002 | `src/numeric/decimal/parsing.rs` | `parse_decimal(text: &str, budget: &mut WorkBudget) -> Result<Decimal, NumericError>` |
| FC-003 | `src/numeric/decimal/comparison.rs` | `compare_decimal(a: &Decimal, b: &Decimal, budget: &mut WorkBudget) -> Result<Ordering, NumericError>` |
| FC-004 | `src/numeric/decimal/arithmetic.rs` | `add_decimal(a: &Decimal, b: &Decimal, budget: &mut WorkBudget) -> Result<Decimal, NumericError>` |
| FC-005 | `src/numeric/decimal/canonical.rs` | `canonical_decimal(value: &Decimal, edition: &EncodingEdition, budget: &mut WorkBudget) -> Result<String, NumericError>` |
| FC-006 | `src/numeric/integer/checked.rs` | `checked_add(a: &BigInt, b: &BigInt, budget: &mut WorkBudget) -> Result<BigInt, NumericError>` |
| FC-007 | `src/numeric/integer/conversion.rs` | `to_i64(value: &BigInt) -> Result<i64, NumericError>` |
| FC-008 | `src/numeric/fractions/rational.rs` | `Rational::new(numerator: BigInt, denominator: BigInt, budget: &mut WorkBudget) -> Result<Rational, NumericError>` |
| FC-009 | `src/numeric/fractions/ratio.rs` | `Ratio::new(value: Rational) -> Ratio` |
| FC-010 | `src/numeric/fractions/percentage.rs` | `Percentage::from_ratio(value: &Ratio, budget: &mut WorkBudget) -> Result<Percentage, NumericError>` |
| FC-011 | `src/numeric/precision/context.rs` | `PrecisionContext::validate(&self) -> Result<(), NumericError>` |
| FC-012 | `src/numeric/precision/exactness.rs` | `Exactness::is_exact(&self) -> bool` |
| FC-013 | `src/numeric/precision/representability.rs` | `is_representable(value: &Rational, scale: Scale, budget: &mut WorkBudget) -> Result<bool, NumericError>` |
| FC-014 | `src/numeric/precision/scale.rs` | `Scale::try_from_i64(value: i64) -> Result<Scale, NumericError>` |
| FC-015 | `src/numeric/rounding/modes.rs` | `RoundingMode::validate_for(&self, policy: &QuantizationPolicy) -> Result<(), NumericError>` |
| FC-016 | `src/numeric/rounding/quantization.rs` | `quantize(value: &Rational, policy: &QuantizationPolicy, budget: &mut WorkBudget) -> Result<Quantized<Decimal>, NumericError>` |
| FC-017 | `src/numeric/rounding/residual.rs` | `residual(original: &Rational, rounded: &Decimal, budget: &mut WorkBudget) -> Result<Rational, NumericError>` |
| FC-018 | `src/numeric/approximation/error_bounds.rs` | `Enclosure::new(lower: Decimal, upper: Decimal) -> Result<Enclosure, NumericError>` |
| FC-019 | `src/numeric/approximation/finite.rs` | `Finite::try_from_f64(value: f64) -> Result<Finite, NumericError>` |
| FC-020 | `src/numeric/approximation/tolerance.rs` | `Tolerance::validate(&self) -> Result<(), NumericError>` |
| FC-021 | `src/numeric/approximation/interpolation.rs` | `interpolate(points: &[Point], x: &Decimal, policy: &InterpolationPolicy, budget: &mut WorkBudget) -> Result<Enclosure, NumericError>` |
| FC-022 | `src/numeric/approximation/solvers.rs` | `solve_root<F: ScalarFunction>(f: &F, bracket: &Interval, policy: &SolverPolicy, budget: &mut WorkBudget) -> Result<RootEvidence, NumericError>` |
| FC-023 | `src/numeric/approximation/transcendental.rs` | `evaluate_transcendental(op: TranscendentalOp, x: &Decimal, ctx: &PrecisionContext, budget: &mut WorkBudget) -> Result<Enclosure, NumericError>` |
| FC-024 | `src/monetary/representation/amount.rs` | `Money::parse(text: &str) -> Result<Money, MoneyError>` |
| FC-025 | `src/monetary/representation/currency_amount.rs` | `CurrencyAmount::new(amount: Money, currency: CurrencyId) -> CurrencyAmount` |
| FC-026 | `src/monetary/representation/signed_amount.rs` | `SignedAmount::new(amount: Money) -> SignedAmount` |
| FC-027 | `src/monetary/arithmetic/addition.rs` | `add_money(a: &CurrencyAmount, b: &CurrencyAmount, budget: &mut WorkBudget) -> Result<CurrencyAmount, MoneyError>` |
| FC-028 | `src/monetary/arithmetic/subtraction.rs` | `subtract_money(a: &CurrencyAmount, b: &CurrencyAmount, budget: &mut WorkBudget) -> Result<CurrencyAmount, MoneyError>` |
| FC-029 | `src/monetary/arithmetic/comparison.rs` | `compare_money(a: &CurrencyAmount, b: &CurrencyAmount) -> Result<Ordering, MoneyError>` |
| FC-030 | `src/monetary/arithmetic/multiplication.rs` | `multiply_money(a: &Money, factor: &Decimal, budget: &mut WorkBudget) -> Result<Money, MoneyError>` |
| FC-031 | `src/monetary/arithmetic/division.rs` | `divide_checked(a: &Money, b: &Money, policy: &DivisionPolicy, budget: &mut WorkBudget) -> Result<DivisionEvidence, MoneyError>` |
| FC-032 | `src/monetary/conversion/exact.rs` | `parse_money_exact(text: &str, budget: &mut WorkBudget) -> Result<Money, MoneyError>` |
| FC-033 | `src/monetary/conversion/loss_detection.rs` | `detect_loss(original: &Decimal, converted: &Decimal, budget: &mut WorkBudget) -> Result<LossEvidence, MoneyError>` |
| FC-034 | `src/monetary/conversion/quantized.rs` | `quantize_money(value: &Money, policy: &QuantizationPolicy, budget: &mut WorkBudget) -> Result<Quantized<Money>, MoneyError>` |
| FC-035 | `src/monetary/allocation/proportional.rs` | `allocate_proportional(total: &Money, recipients: &[RecipientId], policy: &AllocationPolicy, budget: &mut WorkBudget) -> Result<AllocationResult, AllocationError>` |
| FC-036 | `src/monetary/allocation/weighted.rs` | `allocate_checked(total: &Money, shares: &[WeightedShare], policy: &AllocationPolicy, budget: &mut WorkBudget) -> Result<AllocationResult, AllocationError>` |
| FC-037 | `src/monetary/allocation/remainder.rs` | `rank_remainders(shares: &[ExactQuota], budget: &mut WorkBudget) -> Result<Vec<RecipientId>, AllocationError>` |
| FC-038 | `src/monetary/allocation/reconciliation.rs` | `reconcile_allocation(target: &Money, result: &AllocationResult, budget: &mut WorkBudget) -> Result<(), AllocationError>` |
| FC-039 | `src/monetary/validation/amount.rs` | `validate_amount(value: &Money, policy: &AmountPolicy) -> Result<(), MoneyError>` |
| FC-040 | `src/monetary/validation/currency_compatibility.rs` | `require_same_currency(a: &CurrencyId, b: &CurrencyId) -> Result<(), MoneyError>` |
| FC-041 | `src/monetary/validation/scale.rs` | `validate_scale(value: &Money, policy: &ScalePolicy) -> Result<(), MoneyError>` |

Acceptance: compile each signature against the actual provider and consumer, verify type identity and visibility, check all supported feature/target combinations, exercise typed failures and resource budgets, verify historical canonical bytes unchanged. Remaining FC-042–487 require subsequent signature review; no claim of full interface closure.

## Batch 125 — Foundational interface signature reconciliation

Scope FC-042–103 (62 paths); FC-104–156 compatibility and assembly deferred, specialist reference data FC-157 onward deferred. Archive-based review using prior ids.rs, clock.rs, dates.rs, hash.rs and money.rs evidence; no fresh source fetch. All names are proposed, not compiled exports. Generic type declarations and error conversion bindings remain to be specified. No new edges or status promotions.

| Contract | Canonical path | Proposed interface |
|---|---|---|
| FC-042 | `src/foundation/types.rs` | `validate_type_identity(value: &TypeDescriptor, expected: &TypeDescriptor) -> Result<(), CompatibilityError>` |
| FC-043 | `src/foundation/semantics.rs` | `validate_semantics(actual: &SemanticEdition, required: &SemanticEdition) -> Result<(), CompatibilityError>` |
| FC-044 | `src/foundation/invariants.rs` | `check_invariant(value: &InvariantEvidence) -> Result<(), ValidationError>` |
| FC-045 | `src/foundation/capabilities.rs` | `require_capability(set: &CapabilitySet, required: &CapabilityId) -> Result<(), CompatibilityError>` |
| FC-046 | `src/errors/arithmetic.rs` | `ArithmeticError enum: ZeroDenominator, Unrepresentable, BudgetExceeded` |
| FC-047 | `src/errors/compatibility.rs` | `CompatibilityError enum: IncompatibleEdition, CurrencyMismatch, UnsupportedCapability` |
| FC-048 | `src/errors/conversion.rs` | `ConversionError enum: Inexact, InvalidSource, Unrepresentable` |
| FC-049 | `src/errors/representation.rs` | `RepresentationError enum: Malformed, UnsupportedEncoding, NonCanonical` |
| FC-050 | `src/errors/resource.rs` | `ResourceError enum: BudgetExceeded, AllocationFailed, Cancelled` |
| FC-051 | `src/errors/temporal.rs` | `TemporalError enum: InvalidDate, InvalidOffset, OutOfRange, Ambiguous` |
| FC-052 | `src/errors/validation.rs` | `ValidationError enum: Missing, Malformed, Conflict, OutOfRange` |
| FC-053 | `src/primitives/identifiers/representation.rs` | `Identifier::from_parts(namespace: NamespaceId, local: LocalId) -> Result<Identifier, ValidationError>` |
| FC-054 | `src/primitives/identifiers/namespace.rs` | `NamespaceId::parse(text: &str, budget: &mut WorkBudget) -> Result<NamespaceId, ValidationError>` |
| FC-055 | `src/primitives/identifiers/parsing.rs` | `parse_identifier(text: &str, edition: &EncodingEdition, budget: &mut WorkBudget) -> Result<Identifier, ValidationError>` |
| FC-056 | `src/primitives/identifiers/validation.rs` | `validate_identifier(id: &Identifier, policy: &IdentifierPolicy) -> Result<(), ValidationError>` |
| FC-057 | `src/primitives/identifiers/generation.rs` | `generate_identifier(source: &mut impl IdentifierSource, namespace: &NamespaceId, budget: &mut WorkBudget) -> Result<Identifier, ResourceError>` |
| FC-058 | `src/primitives/versions/representation.rs` | `VersionId::parse(text: &str, budget: &mut WorkBudget) -> Result<VersionId, ValidationError>` |
| FC-059 | `src/primitives/versions/comparison.rs` | `compare_versions(a: &VersionId, b: &VersionId, policy: &VersionPolicy) -> Result<Ordering, CompatibilityError>` |
| FC-060 | `src/primitives/versions/progression.rs` | `next_version(current: &VersionId, policy: &VersionPolicy) -> Result<VersionId, ValidationError>` |
| FC-061 | `src/primitives/sequences/representation.rs` | `Sequence::new(value: u64) -> Sequence` |
| FC-062 | `src/primitives/sequences/progression.rs` | `Sequence::next(self) -> Result<Sequence, SequenceError>` |
| FC-063 | `src/primitives/sequences/exhaustion.rs` | `SequenceError enum: Exhausted` |
| FC-064 | `src/primitives/ranges/bounds.rs` | `Bounds::new(lower: Bound<T>, upper: Bound<T>) -> Result<Bounds<T>, ValidationError> where T: Ord` |
| FC-065 | `src/primitives/ranges/intervals.rs` | `Interval::new(start: T, end: T) -> Result<Interval<T>, ValidationError> where T: Ord` |
| FC-066 | `src/primitives/values/comparison.rs` | `compare_values(a: &TypedValue, b: &TypedValue, budget: &mut WorkBudget) -> Result<Ordering, CompatibilityError>` |
| FC-067 | `src/primitives/values/presence.rs` | `Presence<T> enum: Missing, Null, Present(T)` |
| FC-068 | `src/primitives/values/typed_value.rs` | `TypedValue::validate(&self, schema: &ValueSchema, budget: &mut WorkBudget) -> Result<(), ValidationError>` |
| FC-069 | `src/accumulation/sum.rs` | `sum_exact(values: impl Iterator<Item = Money>, budget: &mut WorkBudget) -> Result<Money, ArithmeticError>` |
| FC-070 | `src/accumulation/incremental.rs` | `Accumulator::push(&mut self, value: &Money, budget: &mut WorkBudget) -> Result<(), ArithmeticError>` |
| FC-071 | `src/accumulation/keyed.rs` | `KeyedAccumulator::push(&mut self, key: &Identifier, value: &Money, budget: &mut WorkBudget) -> Result<(), ArithmeticError>` |
| FC-072 | `src/accumulation/merge.rs` | `merge_accumulators(a: &Accumulator, b: &Accumulator, budget: &mut WorkBudget) -> Result<Accumulator, ArithmeticError>` |
| FC-073 | `src/accumulation/ordered.rs` | `accumulate_ordered(items: &[SequencedAmount], budget: &mut WorkBudget) -> Result<Money, ValidationError>` |
| FC-074 | `src/accumulation/signed_movement.rs` | `signed_movement(amount: &Money, direction: MovementDirection) -> Result<Money, ValidationError>` |
| FC-075 | `src/temporal/civil_date.rs` | `CivilDate::new(year: i64, month: u8, day: u8) -> Result<CivilDate, TemporalError>` |
| FC-076 | `src/temporal/instant.rs` | `Instant::from_parts(seconds: i64, nanos: u32) -> Result<Instant, TemporalError>` |
| FC-077 | `src/temporal/duration.rs` | `Duration::from_parts(seconds: i64, nanos: i32) -> Result<Duration, TemporalError>` |
| FC-078 | `src/temporal/offset.rs` | `Offset::from_seconds(seconds: i32) -> Result<Offset, TemporalError>` |
| FC-079 | `src/temporal/interval.rs` | `TemporalInterval::new(start: Instant, end: Instant) -> Result<TemporalInterval, TemporalError>` |
| FC-080 | `src/temporal/parsing.rs` | `parse_instant(text: &str, edition: &TemporalEdition, budget: &mut WorkBudget) -> Result<Instant, TemporalError>` |
| FC-081 | `src/temporal/clocks/contract.rs` | `trait Clock { fn now(&self) -> Result<Instant, TemporalError>; }` |
| FC-082 | `src/temporal/clocks/supplied.rs` | `SuppliedClock::new(instant: Instant) -> SuppliedClock` |
| FC-083 | `src/temporal/clocks/system.rs` | `SystemClock::now(&self) -> Result<Instant, TemporalError>` |
| FC-084 | `src/cryptography/digest/algorithm.rs` | `DigestAlgorithm::resolve(id: &AlgorithmId) -> Result<DigestAlgorithm, CompatibilityError>` |
| FC-085 | `src/cryptography/digest/representation.rs` | `Digest::new(algorithm: DigestAlgorithm, bytes: Vec<u8>) -> Result<Digest, ValidationError>` |
| FC-086 | `src/cryptography/digest/validation.rs` | `validate_digest(value: &Digest) -> Result<(), ValidationError>` |
| FC-087 | `src/cryptography/hashing/sha256.rs` | `sha256(bytes: &[u8], budget: &mut WorkBudget) -> Result<Digest, ResourceError>` |
| FC-088 | `src/cryptography/hashing/streaming.rs` | `trait DigestStream { fn update(&mut self, bytes: &[u8], budget: &mut WorkBudget) -> Result<(), ResourceError>; fn finish(self) -> Result<Digest, ResourceError>; }` |
| FC-089 | `src/cryptography/hashing/verification.rs` | `verify_digest(expected: &Digest, actual: &Digest) -> Result<bool, CompatibilityError>` |
| FC-090 | `src/encoding/binary/base64.rs` | `decode_base64(text: &str, edition: &EncodingEdition, budget: &mut WorkBudget) -> Result<Vec<u8>, RepresentationError>` |
| FC-091 | `src/encoding/binary/hexadecimal.rs` | `decode_hex(text: &str, budget: &mut WorkBudget) -> Result<Vec<u8>, RepresentationError>` |
| FC-092 | `src/encoding/canonical/decimal.rs` | `encode_decimal(value: &Decimal, edition: &EncodingEdition, budget: &mut WorkBudget) -> Result<String, RepresentationError>` |
| FC-093 | `src/encoding/canonical/integer.rs` | `encode_integer(value: &BigInt, edition: &EncodingEdition, budget: &mut WorkBudget) -> Result<String, RepresentationError>` |
| FC-094 | `src/encoding/canonical/ordering.rs` | `compare_canonical_keys(a: &str, b: &str, edition: &EncodingEdition) -> Result<Ordering, RepresentationError>` |
| FC-095 | `src/encoding/canonical/text.rs` | `encode_text(text: &str, edition: &EncodingEdition, budget: &mut WorkBudget) -> Result<Vec<u8>, RepresentationError>` |
| FC-096 | `src/encoding/structured/extraction.rs` | `extract_field<'a>(object: &'a StructuredValue, key: &str) -> Result<Presence<&'a StructuredValue>, ValidationError>` |
| FC-097 | `src/encoding/structured/presence.rs` | `require_present<T>(value: Presence<T>) -> Result<T, ValidationError>` |
| FC-098 | `src/encoding/structured/validation.rs` | `validate_structure(value: &StructuredValue, schema: &ValueSchema, budget: &mut WorkBudget) -> Result<(), ValidationError>` |
| FC-099 | `src/validation/numeric.rs` | `validate_numeric(value: &Decimal, policy: &NumericPolicy, budget: &mut WorkBudget) -> Result<(), ValidationError>` |
| FC-100 | `src/validation/presence.rs` | `validate_presence<T>(value: &Presence<T>, policy: &PresencePolicy) -> Result<(), ValidationError>` |
| FC-101 | `src/validation/range.rs` | `validate_range<T: Ord>(value: &T, bounds: &Bounds<T>) -> Result<(), ValidationError>` |
| FC-102 | `src/validation/resource_budget.rs` | `WorkBudget::charge(&mut self, cost: WorkCost) -> Result<(), ResourceError>` |
| FC-103 | `src/validation/text.rs` | `validate_text(text: &str, policy: &TextPolicy, budget: &mut WorkBudget) -> Result<(), ValidationError>` |

### Qualification rules
Identity generation consumes supplied entropy or authoritative identity source; no claim of uniqueness from local counters. Version comparison requires a declared scheme; sequence exhaustion never wraps. Bounds and intervals explicitly define endpoint inclusion; temporal intervals use half-open semantics and reject reversed endpoints. CivilDate validates month lengths and leap years; instant nanoseconds are normalized and checked; duration and offset policies need explicit ranges. SystemClock is a compatibility adapter, not a scheduling authority; wall clock is not monotonic. Accumulation accepts already qualified currency and movement semantics; no ledger replay or accounting policy. Merge must reject incompatible scopes and duplicate evidence where applicable. Digest equality is not authentication; Security owns signatures and trust. Streaming hashing must use reviewed implementation and reject updates after finalization. Canonical decimal encoding delegates to FC-005, not a second formatter; structured extraction borrows from its input only. Reject duplicate keys before map construction at Wire boundary. Missing/null/present are distinct; malformed is a typed error, not a fourth successful value. WorkBudget charges must be checked before allocation; no fixed business-size limits. Error enums above are illustrative minimum variants; all budgeted functions must preserve resource failure via explicit variants or a shared error wrapper. Generic comparison and validation need budget qualification for unbounded operands. No partial authoritative output on failure.

Acceptance: compile exact signatures and type identities, test exhaustion, malformed input, historical replay, duplicate identities, leap-day boundaries, digest chunk equivalence, and budget failures. No Rust tests executed. Cumulative detailed pass 103/487.

## Batch 126 — Compatibility and module assembly

Fresh complete lib.rs, pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3, blob 73ad8040a697df04af553b24bb660f5b624d1a4a. Twelve public modules and three root reexports observed. Root py_round/py_round2 are binary float parity helpers; favorable_adverse classifies zero as adverse; with_id overwrites existing id on objects and silently ignores nonobjects; secret_from_environment reads process environment, secret_from selects first nonblank trimmed VIMBAI_JWT_SECRET then JWT_SECRET. Proposed migration: presentation parity adapters only; variance policy belongs to consuming domain; structured stamping requires explicit collision policy; secret resolution belongs to Security/deployment integration, preserving compatibility until callers migrate. No current call sites verified.

| Contract | Canonical path | Proposed assembly or adapter contract |
|---|---|---|
| FC-104 | `src/compatibility/deprecated_exports.rs` | Inventory deprecated exports by exact old path and signature; retain only qualified aliases; attach migration edition and consumer evidence. |
| FC-105 | `src/compatibility/legacy_decimal.rs` | adapt_legacy_decimal(value: f64) -> Result<Lossy<Money>, ConversionError>; never recover claimed original precision. |
| FC-106 | `src/compatibility/legacy_decimal_text.rs` | parse_legacy_decimal_text(text: &str, budget: &mut WorkBudget) -> Result<Money, ConversionError>; preserve lexical evidence separately. |
| FC-107 | `src/compatibility/legacy_identifier.rs` | adapt_legacy_identifier(text: &str, namespace: &NamespaceId) -> Result<Identifier, ValidationError>; no uniqueness claim. |
| FC-108 | `src/compatibility/legacy_payload.rs` | extract_legacy_payload(value: &StructuredValue, key: &str) -> Result<Presence<&StructuredValue>, ValidationError>; explicit input lifetime on return. |
| FC-109 | `src/compatibility/legacy_rounding.rs` | legacy_round(value: f64, places: usize) -> f64; preserve only qualified presentation parity; authoritative rounding delegates to FC-016. |
| FC-110 | `src/compatibility/legacy_timestamp.rs` | adapt_legacy_timestamp(value: f64, policy: &TemporalEdition) -> Result<Lossy<Instant>, TemporalError>; reject nonfinite and out-of-range. |
| FC-111 | `src/accumulation/mod.rs` | Declare direct children: incremental, keyed, merge, ordered, signed_movement, sum. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-112 | `src/compatibility/mod.rs` | Declare direct children: deprecated_exports, legacy_decimal, legacy_decimal_text, legacy_identifier, legacy_payload, legacy_rounding, legacy_timestamp. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-113 | `src/cryptography/digest/mod.rs` | Declare direct children: algorithm, representation, validation. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-114 | `src/cryptography/hashing/mod.rs` | Declare direct children: sha256, streaming, verification. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-115 | `src/cryptography/mod.rs` | Declare direct children: digest, hashing. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-116 | `src/encoding/binary/mod.rs` | Declare direct children: base64, hexadecimal. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-117 | `src/encoding/canonical/mod.rs` | Declare direct children: decimal, integer, ordering, text. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-118 | `src/encoding/mod.rs` | Declare direct children: binary, canonical, structured. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-119 | `src/encoding/structured/mod.rs` | Declare direct children: extraction, presence, validation. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-120 | `src/errors/mod.rs` | Declare direct children: arithmetic, compatibility, conversion, representation, resource, temporal, validation. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-121 | `src/foundation/mod.rs` | Declare direct children: capabilities, invariants, semantics, types. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-122 | `src/monetary/allocation/mod.rs` | Declare direct children: proportional, reconciliation, remainder, weighted. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-123 | `src/monetary/arithmetic/mod.rs` | Declare direct children: addition, comparison, division, multiplication, subtraction. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-124 | `src/monetary/conversion/mod.rs` | Declare direct children: exact, loss_detection, quantized. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-125 | `src/monetary/mod.rs` | Declare direct children: allocation, arithmetic, conversion, representation, validation. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-126 | `src/monetary/representation/mod.rs` | Declare direct children: amount, currency_amount, signed_amount. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-127 | `src/monetary/validation/mod.rs` | Declare direct children: amount, currency_compatibility, scale. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-128 | `src/numeric/approximation/mod.rs` | Declare direct children: error_bounds, finite, interpolation, solvers, tolerance, transcendental. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-129 | `src/numeric/decimal/mod.rs` | Declare direct children: arithmetic, canonical, comparison, parsing, representation. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-130 | `src/numeric/fractions/mod.rs` | Declare direct children: percentage, ratio, rational. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-131 | `src/numeric/integer/mod.rs` | Declare direct children: checked, conversion. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-132 | `src/numeric/mod.rs` | Declare direct children: approximation, decimal, fractions, integer, precision, rounding. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-133 | `src/numeric/precision/mod.rs` | Declare direct children: context, exactness, representability, scale. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-134 | `src/numeric/rounding/mod.rs` | Declare direct children: modes, quantization, residual. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-135 | `src/primitives/identifiers/mod.rs` | Declare direct children: generation, namespace, parsing, representation, validation. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-136 | `src/primitives/mod.rs` | Declare direct children: identifiers, ranges, sequences, values, versions. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-137 | `src/primitives/ranges/mod.rs` | Declare direct children: bounds, intervals. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-138 | `src/primitives/sequences/mod.rs` | Declare direct children: exhaustion, progression, representation. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-139 | `src/primitives/values/mod.rs` | Declare direct children: comparison, presence, typed_value. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-140 | `src/primitives/versions/mod.rs` | Declare direct children: comparison, progression, representation. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-141 | `src/temporal/clocks/mod.rs` | Declare direct children: contract, supplied, system. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-142 | `src/temporal/mod.rs` | Declare direct children: civil_date, clocks, duration, instant, interval, offset, parsing. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-143 | `src/validation/mod.rs` | Declare direct children: numeric, presence, range, resource_budget, text. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-144 | `src/clock.rs` | Preserve existing clock exports pending migration; delegate to qualified Clock (FC-081); distinguish clock failure from epoch. |
| FC-145 | `src/currencies.rs` | Preserve currency helpers as adapters to specialist currency registry; unknown code must not silently acquire denomination. |
| FC-146 | `src/iso_currencies.rs` | Retain ISO catalogue compatibility view; provenance and edition owned by Currency; no second registry. |
| FC-147 | `src/dates.rs` | Legacy date functions delegate to validated temporal/calendar primitives; reject impossible dates and invalid offsets. |
| FC-148 | `src/document_money.rs` | Retain document-money adapter; exact lexical decoding and presence semantics; positive rates; no new FX engine. |
| FC-149 | `src/fx.rs` | Legacy FX facade delegates to qualified currency and market-data providers; Accounting owns rate selection policy. |
| FC-150 | `src/hash.rs` | Legacy digest facade delegates to FC-084–089; preserve historical digest bytes; no Ledger Core chain logic. |
| FC-151 | `src/ids.rs` | Retain service_id compatibility export; qualify namespace and entropy before authoritative use; no distributed uniqueness claim. |
| FC-152 | `src/ledger.rs` | Legacy projection only; migrate exact amounts and explicit movement semantics; never authoritative ledger replay. |
| FC-153 | `src/money.rs` | Preserve Money and MoneyError identity at crate root; one implementation; migrate checked division and allocation under qualified contracts. |
| FC-154 | `src/normal.rs` | Route normal distribution functions to Statistics, option pricing to Valuation, payload extraction to encoding; preserve qualified aliases. |
| FC-155 | `src/numbers.rs` | Legacy float presentation only; route exact rounding to FC-016 and locale presentation to Internationalisation. |
| FC-156 | `src/lib.rs` | Keep forbid(unsafe_code), twelve legacy module paths and Money/MoneyError/service_id exports until consumer migration; no new business policy or secret lookup in Common. |

Acceptance: compile old import paths against migration fixtures; check public type identity, no duplicate algorithms, no reverse dependencies, feature combinations, exact historical replay, explicit loss and error propagation. Proposed signatures and assembly are not compiled. No source changes or dependency admissions. Detailed pass 156/487, including assembly contracts rather than artificial function signatures.


## Batch 127 — Reference foundation interfaces

FC-157–207 individually specified in `assurance/REFERENCE-FOUNDATION-SIGNATURE-RECONCILIATION.md`: 51 contracts, cumulative detailed pass 207/487. Fresh currency source evidence; remaining evidence inherited. Proposed signatures and assembly boundaries require compilation and dependency qualification; no status promotion.


## Batch 128 — specialist signature pass
FC-208–267: 60 individual proposals (29 functions, 31 assembly), cumulative 267/487. See `common/rust/crates/common/assurance/CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-SIGNATURE-RECONCILIATION.md`. Fresh numbers.rs evidence confirms legacy float and fixed two-place presentation; no authoritative use. All bindings and compilation pending; baseline 573 provisional edges and 187 incomplete contracts unchanged.


## Batch 129 — specialist signatures
FC-268–308: 41 contracts (23 functions, 18 assembly); cumulative 308/487. See `common/rust/crates/common/assurance/INSTRUMENT-CONTRACT-EVENT-SIGNATURE-RECONCILIATION.md`. Fresh ledger.rs evidence confirms lossy parsing and silent defaults. No new edges or readiness promotion; type binding and compilation pending.


## Batch 130 — specialist signatures
FC-309–362: 54 contracts (26 functions, 28 assembly); cumulative 362/487. See `common/rust/crates/common/assurance/FINANCIAL-STATISTICAL-ACTUARIAL-SIGNATURE-RECONCILIATION.md`. Prior-turn normal.rs evidence confirms tail cancellation risk and unchecked model inputs. No new edges or readiness promotion; type binding and compilation pending.


## Batch 131 — specialist signatures
FC-363–400: 38 contracts (20 functions, 18 assembly); cumulative 400/487. See `common/rust/crates/common/assurance/MARKET-VALUATION-SIGNATURE-RECONCILIATION.md`. Fresh fx.rs evidence confirms missing recorded cutoff and order-dependent ties. No new edges or readiness promotion; type binding and compilation pending.


## Batch 132 — supporting artifact qualification
FC-401–487 individually specified in `assurance/SUPPORTING-ARTIFACT-QUALIFICATION.md` (Common-relative). Cumulative detailed design coverage 487/487; no implementation or test execution. Fresh pinned Common manifest confirms three workspace dependencies. All seven readiness gates remain open; 573 provisional edges unchanged.


## Batch 138 — Module visibility and exports

See `assurance/MODULE-VISIBILITY-EXPORT-QUALIFICATION.md` for all 487 file-level dispositions and fourteen pending extensions. Fresh root source verified; preserve legacy exports, selective facade reexports, private implementation defaults and validated construction. No compile or readiness promotion.
