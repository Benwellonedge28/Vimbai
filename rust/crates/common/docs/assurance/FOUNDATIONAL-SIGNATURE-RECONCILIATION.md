# Foundational signature reconciliation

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


## Batch 180 — Shared foundational work-package enrichment

See `common/rust/crates/common/assurance/FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` for FC-042–103: individual implementation changes, inherited signatures, canonical acceptance and dependency routing. All proposed; no fresh source or Rust execution, no admission or gate closure.
