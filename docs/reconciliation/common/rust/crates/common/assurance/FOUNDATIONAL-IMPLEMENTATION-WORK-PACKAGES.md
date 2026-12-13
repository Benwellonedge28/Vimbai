# Batch 180 — Shared foundational implementation enrichment

Design only. Source evidence inherited from pinned ids.rs, clock.rs, dates.rs, hash.rs and money.rs assessments; no fresh source retrieval. Proposed signatures are not verified exports. G3/G6 remain open.

## FC-042 — `src/foundation/types.rs`

- **Responsibility:** Shared opaque scalar and marker types
- **Inputs:** Validated scalar and type marker
- **Outputs:** Typed value
- **Invariant:** No competing Money or domain identity
- **Failure:** Invalid representation
- **Prerequisite anchor:** numeric representation
- **Acceptance counterexample:** Reject constructing a monetary value through a generic unchecked scalar.

**Proposed interface:** `validate_type_identity(value: &TypeDescriptor, expected: &TypeDescriptor) -> Result<(), CompatibilityError>`

**Implementation change:** Compare qualified type identity and edition, not display names.

**Inherited dependency routing:**

| FC-042 | `src/foundation/types.rs` | 1 | 3 |  | FC-001 | Reject constructing a monetary value through a generic unchecked scalar. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-043 — `src/foundation/semantics.rs`

- **Responsibility:** Declare exactness and interpretation metadata
- **Inputs:** Semantic version and declared interpretation
- **Outputs:** Validated semantic descriptor
- **Invariant:** Interpretation is explicit and versioned
- **Failure:** Unknown interpretation
- **Prerequisite anchor:** version representation
- **Acceptance counterexample:** Reject interpreting an unknown precision convention as exact.

**Proposed interface:** `validate_semantics(actual: &SemanticEdition, required: &SemanticEdition) -> Result<(), CompatibilityError>`

**Implementation change:** Resolve semantic edition explicitly; reject unsupported compatibility.

**Inherited dependency routing:**

| FC-043 | `src/foundation/semantics.rs` | 1 | 3 |  | FC-058 | Reject interpreting an unknown precision convention as exact. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-044 — `src/foundation/invariants.rs`

- **Responsibility:** Compose generic invariant predicates
- **Inputs:** Value and named predicates
- **Outputs:** Validated result or violations
- **Invariant:** All required predicates must pass
- **Failure:** Failed or unavailable predicate
- **Prerequisite anchor:** errors/validation
- **Acceptance counterexample:** One failed predicate cannot yield success.

**Proposed interface:** `check_invariant(value: &InvariantEvidence) -> Result<(), ValidationError>`

**Implementation change:** Validate evidence against named invariant; missing evidence is not success.

**Inherited dependency routing:**

| FC-044 | `src/foundation/invariants.rs` | 2 | 2 | FC-052 |  | One failed predicate cannot yield success. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-045 — `src/foundation/capabilities.rs`

- **Responsibility:** Describe supported primitive operations
- **Inputs:** Operation and implementation descriptor
- **Outputs:** Capability evidence
- **Invariant:** Support is explicit, not inferred from availability
- **Failure:** Unsupported operation
- **Prerequisite anchor:** foundation/semantics
- **Acceptance counterexample:** Reject unsupported exact conversion instead of rounding.

**Proposed interface:** `require_capability(set: &CapabilitySet, required: &CapabilityId) -> Result<(), CompatibilityError>`

**Implementation change:** Check supplied capability set without performing authorisation.

**Inherited dependency routing:**

| FC-045 | `src/foundation/capabilities.rs` | 2 | 4 | FC-043 |  | Reject unsupported exact conversion instead of rounding. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-046 — `src/errors/arithmetic.rs`

- **Responsibility:** Classify arithmetic failures
- **Inputs:** Operation failure category
- **Outputs:** Typed arithmetic error
- **Invariant:** Undefined and overflow distinct
- **Failure:** Unrecognized category at decode
- **Prerequisite anchor:** none
- **Acceptance counterexample:** Division by zero distinct from nonconvergence.

**Proposed interface:** `ArithmeticError enum: ZeroDenominator, Unrepresentable, BudgetExceeded`

**Implementation change:** Define typed arithmetic failures preserving resource causes.

**Inherited dependency routing:**

| FC-046 | `src/errors/arithmetic.rs` | 1 | 1 |  |  | Division by zero distinct from nonconvergence. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-047 — `src/errors/compatibility.rs`

- **Responsibility:** Classify unsupported versions and migration failures
- **Inputs:** Version and compatibility outcome
- **Outputs:** Typed compatibility error
- **Invariant:** No unknown version defaults
- **Failure:** Malformed error encoding
- **Prerequisite anchor:** none
- **Acceptance counterexample:** Unknown format remains unsupported.

**Proposed interface:** `CompatibilityError enum: IncompatibleEdition, CurrencyMismatch, UnsupportedCapability`

**Implementation change:** Distinguish edition, currency and capability conflicts without silent conversion.

**Inherited dependency routing:**

| FC-047 | `src/errors/compatibility.rs` | 1 | 1 |  |  | Unknown format remains unsupported. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-048 — `src/errors/conversion.rs`

- **Responsibility:** Classify conversion failures
- **Inputs:** Source and target representation categories
- **Outputs:** Typed conversion error
- **Invariant:** Loss and incompatibility distinct
- **Failure:** Malformed category
- **Prerequisite anchor:** none
- **Acceptance counterexample:** Precision loss distinct from currency mismatch.

**Proposed interface:** `ConversionError enum: Inexact, InvalidSource, Unrepresentable`

**Implementation change:** Preserve conversion loss and source validity as distinct failures.

**Inherited dependency routing:**

| FC-048 | `src/errors/conversion.rs` | 1 | 1 |  |  | Precision loss distinct from currency mismatch. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-049 — `src/errors/representation.rs`

- **Responsibility:** Classify malformed primitive values
- **Inputs:** Representation category and safe location
- **Outputs:** Typed representation error
- **Invariant:** No raw secret payload
- **Failure:** Invalid diagnostic metadata
- **Prerequisite anchor:** none
- **Acceptance counterexample:** Malformed decimal does not leak original sensitive text.

**Proposed interface:** `RepresentationError enum: Malformed, UnsupportedEncoding, NonCanonical`

**Implementation change:** Separate malformed, unsupported and noncanonical encoding.

**Inherited dependency routing:**

| FC-049 | `src/errors/representation.rs` | 1 | 1 |  |  | Malformed decimal does not leak original sensitive text. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-050 — `src/errors/resource.rs`

- **Responsibility:** Represent exhausted computation budgets
- **Inputs:** Resource kind and budget outcome
- **Outputs:** Typed resource error
- **Invariant:** Exhaustion never means invalid financial value
- **Failure:** Invalid budget metadata
- **Prerequisite anchor:** none
- **Acceptance counterexample:** Memory budget failure is not zero result.

**Proposed interface:** `ResourceError enum: BudgetExceeded, AllocationFailed, Cancelled`

**Implementation change:** Preserve cancellation, allocation failure and budget exhaustion distinctly.

**Inherited dependency routing:**

| FC-050 | `src/errors/resource.rs` | 1 | 1 |  |  | Memory budget failure is not zero result. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-051 — `src/errors/temporal.rs`

- **Responsibility:** Classify temporal failures
- **Inputs:** Temporal operation and failure category
- **Outputs:** Typed temporal error
- **Invariant:** Ambiguity distinct from invalid date
- **Failure:** Invalid category
- **Prerequisite anchor:** none
- **Acceptance counterexample:** Ambiguous local time not silently resolved.

**Proposed interface:** `TemporalError enum: InvalidDate, InvalidOffset, OutOfRange, Ambiguous`

**Implementation change:** Distinguish invalid civil values, offsets and ambiguous times.

**Inherited dependency routing:**

| FC-051 | `src/errors/temporal.rs` | 1 | 1 |  |  | Ambiguous local time not silently resolved. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-052 — `src/errors/validation.rs`

- **Responsibility:** Represent failed generic predicates
- **Inputs:** Predicate identifier and safe evidence
- **Outputs:** Typed validation error
- **Invariant:** Unknown evidence never implies success
- **Failure:** Malformed predicate identifier
- **Prerequisite anchor:** none
- **Acceptance counterexample:** Missing evidence differs from false predicate.

**Proposed interface:** `ValidationError enum: Missing, Malformed, Conflict, OutOfRange`

**Implementation change:** Keep missing, malformed, conflict and range failures distinct.

**Inherited dependency routing:**

| FC-052 | `src/errors/validation.rs` | 1 | 1 |  |  | Missing evidence differs from false predicate. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-053 — `src/primitives/identifiers/representation.rs`

- **Responsibility:** Opaque typed identifier representation
- **Inputs:** Validated identifier bytes and namespace
- **Outputs:** Typed identifier
- **Invariant:** No implicit cross-namespace equality
- **Failure:** Invalid representation
- **Prerequisite anchor:** errors/representation
- **Acceptance counterexample:** Same bytes in two namespaces remain distinct.

**Proposed interface:** `Identifier::from_parts(namespace: NamespaceId, local: LocalId) -> Result<Identifier, ValidationError>`

**Implementation change:** Compose validated namespace and local identity without ambiguous delimiters.

**Inherited dependency routing:**

| FC-053 | `src/primitives/identifiers/representation.rs` | 2 | 2 | FC-049 |  | Same bytes in two namespaces remain distinct. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-054 — `src/primitives/identifiers/namespace.rs`

- **Responsibility:** Define identifier scope descriptors
- **Inputs:** Namespace and scope labels
- **Outputs:** Validated namespace
- **Invariant:** Scope does not grant authorization
- **Failure:** Malformed scope
- **Prerequisite anchor:** errors/validation
- **Acceptance counterexample:** Book identifier cannot authorize access.

**Proposed interface:** `NamespaceId::parse(text: &str, budget: &mut WorkBudget) -> Result<NamespaceId, ValidationError>`

**Implementation change:** Validate namespace grammar and reserve parsing work before allocation.

**Inherited dependency routing:**

| FC-054 | `src/primitives/identifiers/namespace.rs` | 2 | 2 | FC-052 |  | Book identifier cannot authorize access. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-055 — `src/primitives/identifiers/parsing.rs`

- **Responsibility:** Decode identifier formats losslessly
- **Inputs:** Encoded identifier and format version
- **Outputs:** Typed identifier
- **Invariant:** No silent trimming or normalization
- **Failure:** Malformed or unsupported encoding
- **Prerequisite anchor:** identifiers/representation
- **Acceptance counterexample:** Reject trailing unexpected bytes.

**Proposed interface:** `parse_identifier(text: &str, edition: &EncodingEdition, budget: &mut WorkBudget) -> Result<Identifier, ValidationError>`

**Implementation change:** Parse according to explicit encoding edition; reject ambiguous forms.

**Inherited dependency routing:**

| FC-055 | `src/primitives/identifiers/parsing.rs` | 3 | 3 | FC-053 |  | Reject trailing unexpected bytes. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-056 — `src/primitives/identifiers/validation.rs`

- **Responsibility:** Check identifier structural constraints
- **Inputs:** Identifier and declared format
- **Outputs:** Validated identifier
- **Invariant:** No database existence or authority claims
- **Failure:** Invalid format
- **Prerequisite anchor:** identifiers/namespace
- **Acceptance counterexample:** Structurally valid unknown account is not verified existent.

**Proposed interface:** `validate_identifier(id: &Identifier, policy: &IdentifierPolicy) -> Result<(), ValidationError>`

**Implementation change:** Apply supplied identifier policy without claiming global uniqueness.

**Inherited dependency routing:**

| FC-056 | `src/primitives/identifiers/validation.rs` | 3 | 3 | FC-054 |  | Structurally valid unknown account is not verified existent. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-057 — `src/primitives/identifiers/generation.rs`

- **Responsibility:** Construct identifiers using supplied generation evidence
- **Inputs:** Generator input and namespace
- **Outputs:** Candidate identifier
- **Invariant:** No uniqueness claim without external enforcement
- **Failure:** Entropy or generation failure
- **Prerequisite anchor:** identifiers/representation
- **Acceptance counterexample:** Repeated supplied entropy cannot guarantee uniqueness.

**Proposed interface:** `generate_identifier(source: &mut impl IdentifierSource, namespace: &NamespaceId, budget: &mut WorkBudget) -> Result<Identifier, ResourceError>`

**Implementation change:** Consume supplied identity source; propagate failure without counter fallback.

**Inherited dependency routing:**

| FC-057 | `src/primitives/identifiers/generation.rs` | 3 | 3 | FC-053 |  | Repeated supplied entropy cannot guarantee uniqueness. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-058 — `src/primitives/versions/representation.rs`

- **Responsibility:** Represent version identity
- **Inputs:** Validated version components
- **Outputs:** Typed version
- **Invariant:** Version is not a timestamp
- **Failure:** Malformed version
- **Prerequisite anchor:** errors/representation
- **Acceptance counterexample:** Reject negative version component where unsigned required.

**Proposed interface:** `VersionId::parse(text: &str, budget: &mut WorkBudget) -> Result<VersionId, ValidationError>`

**Implementation change:** Parse version according to declared scheme and budget.

**Inherited dependency routing:**

| FC-058 | `src/primitives/versions/representation.rs` | 2 | 2 | FC-049 |  | Reject negative version component where unsigned required. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-059 — `src/primitives/versions/comparison.rs`

- **Responsibility:** Compare versions under declared scheme
- **Inputs:** Two versions and comparison scheme
- **Outputs:** Ordering or incomparable
- **Invariant:** Different schemes not silently ordered
- **Failure:** Incompatible scheme
- **Prerequisite anchor:** versions/representation
- **Acceptance counterexample:** Opaque revision cannot be compared numerically.

**Proposed interface:** `compare_versions(a: &VersionId, b: &VersionId, policy: &VersionPolicy) -> Result<Ordering, CompatibilityError>`

**Implementation change:** Compare only compatible version schemes; avoid lexical ordering by default.

**Inherited dependency routing:**

| FC-059 | `src/primitives/versions/comparison.rs` | 3 | 3 | FC-058 |  | Opaque revision cannot be compared numerically. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-060 — `src/primitives/versions/progression.rs`

- **Responsibility:** Advance monotonic version where scheme permits
- **Inputs:** Version and explicit increment
- **Outputs:** Next version
- **Invariant:** No wraparound or reuse
- **Failure:** Exhaustion or unsupported scheme
- **Prerequisite anchor:** versions/representation
- **Acceptance counterexample:** Maximum bounded version fails on increment.

**Proposed interface:** `next_version(current: &VersionId, policy: &VersionPolicy) -> Result<VersionId, ValidationError>`

**Implementation change:** Check progression under explicit version policy; reject overflow.

**Inherited dependency routing:**

| FC-060 | `src/primitives/versions/progression.rs` | 3 | 3 | FC-058 |  | Maximum bounded version fails on increment. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-061 — `src/primitives/sequences/representation.rs`

- **Responsibility:** Represent scoped sequence values
- **Inputs:** Scope and validated ordinal
- **Outputs:** Typed sequence
- **Invariant:** No assignment of ledger position
- **Failure:** Invalid ordinal
- **Prerequisite anchor:** errors/representation
- **Acceptance counterexample:** Different scopes remain distinct.

**Proposed interface:** `Sequence::new(value: u64) -> Sequence`

**Implementation change:** Preserve exact sequence value; do not imply distributed ordering.

**Inherited dependency routing:**

| FC-061 | `src/primitives/sequences/representation.rs` | 2 | 2 | FC-049 |  | Different scopes remain distinct. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-062 — `src/primitives/sequences/progression.rs`

- **Responsibility:** Compute checked successor or offset
- **Inputs:** Sequence and offset
- **Outputs:** Candidate sequence
- **Invariant:** No durable reservation implied
- **Failure:** Overflow or invalid offset
- **Prerequisite anchor:** sequences/representation
- **Acceptance counterexample:** Concurrent callers may propose same successor; DB resolves.

**Proposed interface:** `Sequence::next(self) -> Result<Sequence, SequenceError>`

**Implementation change:** Use checked increment and return exhaustion rather than wrap.

**Inherited dependency routing:**

| FC-062 | `src/primitives/sequences/progression.rs` | 3 | 3 | FC-061 |  | Concurrent callers may propose same successor; DB resolves. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-063 — `src/primitives/sequences/exhaustion.rs`

- **Responsibility:** Detect representability and capacity exhaustion
- **Inputs:** Sequence and declared representation bounds
- **Outputs:** Capacity outcome
- **Invariant:** No arbitrary business ceiling
- **Failure:** Invalid bounds
- **Prerequisite anchor:** sequences/representation
- **Acceptance counterexample:** Maximum bounded sequence never wraps to genesis.

**Proposed interface:** `SequenceError enum: Exhausted`

**Implementation change:** Expose stable exhaustion error without automatic reset.

**Inherited dependency routing:**

| FC-063 | `src/primitives/sequences/exhaustion.rs` | 3 | 3 | FC-061 |  | Maximum bounded sequence never wraps to genesis. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-064 — `src/primitives/ranges/bounds.rs`

- **Responsibility:** Represent open closed and unbounded endpoints
- **Inputs:** Endpoint and inclusion kind
- **Outputs:** Typed bound
- **Invariant:** Unbounded is not zero
- **Failure:** Invalid endpoint
- **Prerequisite anchor:** errors/representation
- **Acceptance counterexample:** Unbounded lower endpoint differs from zero.

**Proposed interface:** `Bounds::new(lower: Bound<T>, upper: Bound<T>) -> Result<Bounds<T>, ValidationError> where T: Ord`

**Implementation change:** Validate endpoint ordering and inclusion including empty bounds policy.

**Inherited dependency routing:**

| FC-064 | `src/primitives/ranges/bounds.rs` | 2 | 2 | FC-049 |  | Unbounded lower endpoint differs from zero. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-065 — `src/primitives/ranges/intervals.rs`

- **Responsibility:** Compare and intersect generic ordered ranges
- **Inputs:** Compatible bounds
- **Outputs:** Interval or empty result
- **Invariant:** Endpoint inclusion preserved
- **Failure:** Incomparable endpoints
- **Prerequisite anchor:** ranges/bounds
- **Acceptance counterexample:** Adjacent half-open intervals do not overlap.

**Proposed interface:** `Interval::new(start: T, end: T) -> Result<Interval<T>, ValidationError> where T: Ord`

**Implementation change:** Validate interval order and explicitly define endpoint inclusion.

**Inherited dependency routing:**

| FC-065 | `src/primitives/ranges/intervals.rs` | 3 | 3 | FC-064 |  | Adjacent half-open intervals do not overlap. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-066 — `src/primitives/values/comparison.rs`

- **Responsibility:** Compare compatible typed values
- **Inputs:** Two values and comparison semantics
- **Outputs:** Ordering or incomparable
- **Invariant:** No implicit unit or currency conversion
- **Failure:** Incompatible types
- **Prerequisite anchor:** values/typed_value
- **Acceptance counterexample:** USD and EUR cannot be ordered as amounts.

**Proposed interface:** `compare_values(a: &TypedValue, b: &TypedValue, budget: &mut WorkBudget) -> Result<Ordering, CompatibilityError>`

**Implementation change:** Compare compatible typed values only; reserve comparison work.

**Inherited dependency routing:**

| FC-066 | `src/primitives/values/comparison.rs` | 3 | 5 | FC-068 |  | USD and EUR cannot be ordered as amounts. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-067 — `src/primitives/values/presence.rs`

- **Responsibility:** Distinguish absent unknown and present values
- **Inputs:** Declared presence state
- **Outputs:** Typed presence
- **Invariant:** Absent never equals zero
- **Failure:** Invalid state encoding
- **Prerequisite anchor:** errors/representation
- **Acceptance counterexample:** Unknown amount not replaced with zero.

**Proposed interface:** `Presence<T> enum: Missing, Null, Present(T)`

**Implementation change:** Represent missing, null and present distinctly; malformed remains error.

**Inherited dependency routing:**

| FC-067 | `src/primitives/values/presence.rs` | 2 | 2 | FC-049 |  | Unknown amount not replaced with zero. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-068 — `src/primitives/values/typed_value.rs`

- **Responsibility:** Associate value with semantic type
- **Inputs:** Value and validated type descriptor
- **Outputs:** Typed value
- **Invariant:** No bypass of specialized validation
- **Failure:** Invalid type binding
- **Prerequisite anchor:** foundation/types
- **Acceptance counterexample:** Generic wrapper cannot manufacture validated Money.

**Proposed interface:** `TypedValue::validate(&self, schema: &ValueSchema, budget: &mut WorkBudget) -> Result<(), ValidationError>`

**Implementation change:** Validate against supplied schema with checked traversal budget.

**Inherited dependency routing:**

| FC-068 | `src/primitives/values/typed_value.rs` | 2 | 4 | FC-042 |  | Generic wrapper cannot manufacture validated Money. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-069 — `src/accumulation/sum.rs`

- **Responsibility:** Accumulate compatible exact values
- **Inputs:** Stream of values and context
- **Outputs:** Exact total
- **Invariant:** No silent rounding or incompatible mixing
- **Failure:** Arithmetic or resource failure
- **Prerequisite anchor:** numeric/decimal arithmetic
- **Acceptance counterexample:** Cancellation of large opposite amounts retains small residual.

**Proposed interface:** `sum_exact(values: impl Iterator<Item = Money>, budget: &mut WorkBudget) -> Result<Money, ArithmeticError>`

**Implementation change:** Accumulate exact Money with checked growth and no implicit currency conversion.

**Inherited dependency routing:**

| FC-069 | `src/accumulation/sum.rs` | 1 | 4 |  | FC-004 | Cancellation of large opposite amounts retains small residual. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-070 — `src/accumulation/incremental.rs`

- **Responsibility:** Update exact accumulator incrementally
- **Inputs:** Prior accumulator and new value
- **Outputs:** Updated accumulator
- **Invariant:** Failed update leaves prior state intact
- **Failure:** Incompatible input or budget exhaustion
- **Prerequisite anchor:** accumulation/sum
- **Acceptance counterexample:** Rejected currency input leaves total unchanged.

**Proposed interface:** `Accumulator::push(&mut self, value: &Money, budget: &mut WorkBudget) -> Result<(), ArithmeticError>`

**Implementation change:** Stage update before committing accumulator state; failure leaves state unchanged.

**Inherited dependency routing:**

| FC-070 | `src/accumulation/incremental.rs` | 2 | 5 | FC-069 |  | Rejected currency input leaves total unchanged. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-071 — `src/accumulation/keyed.rs`

- **Responsibility:** Group exact totals by explicit keys
- **Inputs:** Keyed values and key semantics
- **Outputs:** Keyed totals
- **Invariant:** No accidental cross-scope merge
- **Failure:** Invalid key or incompatible value
- **Prerequisite anchor:** accumulation/incremental
- **Acceptance counterexample:** Identical account labels in different scopes remain separate.

**Proposed interface:** `KeyedAccumulator::push(&mut self, key: &Identifier, value: &Money, budget: &mut WorkBudget) -> Result<(), ArithmeticError>`

**Implementation change:** Validate key and scope; reserve map growth before insertion.

**Inherited dependency routing:**

| FC-071 | `src/accumulation/keyed.rs` | 3 | 6 | FC-070 |  | Identical account labels in different scopes remain separate. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-072 — `src/accumulation/merge.rs`

- **Responsibility:** Combine compatible partial accumulators
- **Inputs:** Partial states and context
- **Outputs:** Merged state
- **Invariant:** Exact result independent of partition
- **Failure:** Incompatible context
- **Prerequisite anchor:** accumulation/sum
- **Acceptance counterexample:** Different partitionings yield identical exact total.

**Proposed interface:** `merge_accumulators(a: &Accumulator, b: &Accumulator, budget: &mut WorkBudget) -> Result<Accumulator, ArithmeticError>`

**Implementation change:** Require compatible scopes and disjoint evidence where applicable; stage merge.

**Inherited dependency routing:**

| FC-072 | `src/accumulation/merge.rs` | 2 | 5 | FC-069 |  | Different partitionings yield identical exact total. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-073 — `src/accumulation/ordered.rs`

- **Responsibility:** Fold order-sensitive values deterministically
- **Inputs:** Ordered stream and explicit ordering evidence
- **Outputs:** Fold result
- **Invariant:** No implicit arrival-order authority
- **Failure:** Missing or conflicting ordering
- **Prerequisite anchor:** primitives/sequences
- **Acceptance counterexample:** Reordered transport cannot establish ledger order.

**Proposed interface:** `accumulate_ordered(items: &[SequencedAmount], budget: &mut WorkBudget) -> Result<Money, ValidationError>`

**Implementation change:** Validate sequence ordering and duplicate policy before reduction.

**Inherited dependency routing:**

| FC-073 | `src/accumulation/ordered.rs` | 1 | 5 |  | FC-138 | Reordered transport cannot establish ledger order. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-074 — `src/accumulation/signed_movement.rs`

- **Responsibility:** Aggregate generic signed exact movements
- **Inputs:** Signed values with compatible tags
- **Outputs:** Net and directional totals
- **Invariant:** No journal validation or posting authority
- **Failure:** Incompatible tags
- **Prerequisite anchor:** accumulation/sum
- **Acceptance counterexample:** Net zero does not prove valid double entry.

**Proposed interface:** `signed_movement(amount: &Money, direction: MovementDirection) -> Result<Money, ValidationError>`

**Implementation change:** Apply explicit movement direction once; reject incompatible sign policy.

**Inherited dependency routing:**

| FC-074 | `src/accumulation/signed_movement.rs` | 2 | 5 | FC-069 |  | Net zero does not prove valid double entry. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-075 — `src/temporal/civil_date.rs`

- **Responsibility:** Represent validated civil date
- **Inputs:** Calendar-tagged date components
- **Outputs:** Civil date
- **Invariant:** No fiscal policy or timezone inference
- **Failure:** Invalid date or unsupported calendar
- **Prerequisite anchor:** errors/temporal
- **Acceptance counterexample:** Reject February 30 in Gregorian calendar.

**Proposed interface:** `CivilDate::new(year: i64, month: u8, day: u8) -> Result<CivilDate, TemporalError>`

**Implementation change:** Validate month length and Gregorian leap rule under declared calendar.

**Inherited dependency routing:**

| FC-075 | `src/temporal/civil_date.rs` | 2 | 2 | FC-051 |  | Reject February 30 in Gregorian calendar. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-076 — `src/temporal/instant.rs`

- **Responsibility:** Represent absolute time with explicit scale
- **Inputs:** Timestamp and time scale
- **Outputs:** Instant
- **Invariant:** No proof of causal ordering
- **Failure:** Unsupported scale or invalid value
- **Prerequisite anchor:** errors/temporal
- **Acceptance counterexample:** Equal instants do not establish transaction identity.

**Proposed interface:** `Instant::from_parts(seconds: i64, nanos: u32) -> Result<Instant, TemporalError>`

**Implementation change:** Validate nanos range and checked seconds; avoid floating epoch conversion.

**Inherited dependency routing:**

| FC-076 | `src/temporal/instant.rs` | 2 | 2 | FC-051 |  | Equal instants do not establish transaction identity. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-077 — `src/temporal/duration.rs`

- **Responsibility:** Represent exact elapsed duration
- **Inputs:** Integer or exact decimal magnitude and unit
- **Outputs:** Duration
- **Invariant:** No implicit calendar-month conversion
- **Failure:** Unrepresentable duration
- **Prerequisite anchor:** numeric representation
- **Acceptance counterexample:** One month cannot silently become 30 days.

**Proposed interface:** `Duration::from_parts(seconds: i64, nanos: i32) -> Result<Duration, TemporalError>`

**Implementation change:** Normalize signed duration with checked arithmetic and explicit convention.

**Inherited dependency routing:**

| FC-077 | `src/temporal/duration.rs` | 1 | 3 |  | FC-001 | One month cannot silently become 30 days. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-078 — `src/temporal/offset.rs`

- **Responsibility:** Represent explicit UTC offset
- **Inputs:** Signed offset and format
- **Outputs:** Offset
- **Invariant:** Offset is not timezone identity
- **Failure:** Invalid offset
- **Prerequisite anchor:** errors/temporal
- **Acceptance counterexample:** Same offset does not imply same zone.

**Proposed interface:** `Offset::from_seconds(seconds: i32) -> Result<Offset, TemporalError>`

**Implementation change:** Validate offset under declared edition; reject unsupported values.

**Inherited dependency routing:**

| FC-078 | `src/temporal/offset.rs` | 2 | 2 | FC-051 |  | Same offset does not imply same zone. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-079 — `src/temporal/interval.rs`

- **Responsibility:** Represent temporal interval with explicit boundaries
- **Inputs:** Compatible instants or civil dates and bounds
- **Outputs:** Temporal interval
- **Invariant:** No period closing policy
- **Failure:** Incompatible scales or inverted bounds
- **Prerequisite anchor:** primitives/ranges/intervals
- **Acceptance counterexample:** Adjacent half-open reporting windows avoid double counting.

**Proposed interface:** `TemporalInterval::new(start: Instant, end: Instant) -> Result<TemporalInterval, TemporalError>`

**Implementation change:** Use half-open interval semantics; reject reversed endpoints.

**Inherited dependency routing:**

| FC-079 | `src/temporal/interval.rs` | 4 | 4 | FC-065 |  | Adjacent half-open reporting windows avoid double counting. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-080 — `src/temporal/parsing.rs`

- **Responsibility:** Decode versioned temporal formats
- **Inputs:** Text and format specification
- **Outputs:** Validated temporal value
- **Invariant:** No inferred timezone or locale
- **Failure:** Ambiguous or malformed input
- **Prerequisite anchor:** temporal/instant and civil_date
- **Acceptance counterexample:** Reject ambiguous local timestamp when instant required.

**Proposed interface:** `parse_instant(text: &str, edition: &TemporalEdition, budget: &mut WorkBudget) -> Result<Instant, TemporalError>`

**Implementation change:** Parse exact timestamp and offset under edition; reject ambiguous local time.

**Inherited dependency routing:**

| FC-080 | `src/temporal/parsing.rs` | 3 | 3 | FC-076 | FC-075 | Reject ambiguous local timestamp when instant required. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-081 — `src/temporal/clocks/contract.rs`

- **Responsibility:** Define clock evidence interface
- **Inputs:** Clock request and declared semantics
- **Outputs:** Time observation or failure
- **Invariant:** Wall clock and monotonic clock distinct
- **Failure:** Unavailable clock
- **Prerequisite anchor:** temporal/instant and duration
- **Acceptance counterexample:** Wall clock cannot supply monotonic elapsed guarantee.

**Proposed interface:** `trait Clock { fn now(&self) -> Result<Instant, TemporalError>; }`

**Implementation change:** Expose fallible supplied clock contract; no monotonicity promise.

**Inherited dependency routing:**

| FC-081 | `src/temporal/clocks/contract.rs` | 3 | 4 | FC-076 | FC-077 | Wall clock cannot supply monotonic elapsed guarantee. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-082 — `src/temporal/clocks/supplied.rs`

- **Responsibility:** Provide explicit deterministic clock observations
- **Inputs:** Caller-supplied observation sequence
- **Outputs:** Observation or exhaustion
- **Invariant:** No hidden system time fallback
- **Failure:** Exhausted supplied observations
- **Prerequisite anchor:** clocks/contract
- **Acceptance counterexample:** Replay produces identical observations.

**Proposed interface:** `SuppliedClock::new(instant: Instant) -> SuppliedClock`

**Implementation change:** Return immutable supplied instant for reproducible calculations.

**Inherited dependency routing:**

| FC-082 | `src/temporal/clocks/supplied.rs` | 4 | 5 | FC-081 |  | Replay produces identical observations. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-083 — `src/temporal/clocks/system.rs`

- **Responsibility:** Adapt platform clock to clock contract
- **Inputs:** Platform observation and declared scale
- **Outputs:** Observation or typed failure
- **Invariant:** No hidden use in pure validation
- **Failure:** Platform clock unavailable
- **Prerequisite anchor:** clocks/contract
- **Acceptance counterexample:** Clock rollback does not establish reversed ledger sequence.

**Proposed interface:** `SystemClock::now(&self) -> Result<Instant, TemporalError>`

**Implementation change:** Convert system clock errors explicitly; never substitute epoch zero.

**Inherited dependency routing:**

| FC-083 | `src/temporal/clocks/system.rs` | 4 | 5 | FC-081 |  | Clock rollback does not establish reversed ledger sequence. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-084 — `src/cryptography/digest/algorithm.rs`



**Proposed interface:** `DigestAlgorithm::resolve(id: &AlgorithmId) -> Result<DigestAlgorithm, CompatibilityError>`

**Implementation change:** Resolve supported digest algorithm and edition; no silent fallback.

**Inherited dependency routing:**

| FC-084 | `src/cryptography/digest/algorithm.rs` | 2 | 2 | FC-047 |  | Unknown algorithm cannot fall back to SHA-256. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-085 — `src/cryptography/digest/representation.rs`



**Proposed interface:** `Digest::new(algorithm: DigestAlgorithm, bytes: Vec<u8>) -> Result<Digest, ValidationError>`

**Implementation change:** Validate digest length against algorithm before construction.

**Inherited dependency routing:**

| FC-085 | `src/cryptography/digest/representation.rs` | 3 | 3 | FC-084 |  | Equal bytes under distinct algorithms are not equal digests. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-086 — `src/cryptography/digest/validation.rs`



**Proposed interface:** `validate_digest(value: &Digest) -> Result<(), ValidationError>`

**Implementation change:** Check algorithm and representation without claiming authenticity.

**Inherited dependency routing:**

| FC-086 | `src/cryptography/digest/validation.rs` | 4 | 4 | FC-085 |  | Valid digest alone cannot authenticate a ledger. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-087 — `src/cryptography/hashing/sha256.rs`



**Proposed interface:** `sha256(bytes: &[u8], budget: &mut WorkBudget) -> Result<Digest, ResourceError>`

**Implementation change:** Delegate one-shot SHA256 to reviewed streaming implementation; check length.

**Inherited dependency routing:**

| FC-087 | `src/cryptography/hashing/sha256.rs` | 4 | 4 | FC-085 |  | Empty input matches published SHA-256 vector. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-088 — `src/cryptography/hashing/streaming.rs`



**Proposed interface:** `trait DigestStream { fn update(&mut self, bytes: &[u8], budget: &mut WorkBudget) -> Result<(), ResourceError>; fn finish(self) -> Result<Digest, ResourceError>; }`

**Implementation change:** Reserve update work before mutation; check total bit length; consume on finish.

**Inherited dependency routing:**

| FC-088 | `src/cryptography/hashing/streaming.rs` | 5 | 5 | FC-087 |  | Interrupted stream never returns complete digest. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-089 — `src/cryptography/hashing/verification.rs`



**Proposed interface:** `verify_digest(expected: &Digest, actual: &Digest) -> Result<bool, CompatibilityError>`

**Implementation change:** Compare qualified algorithm and bytes; digest match is not authentication.

**Inherited dependency routing:**

| FC-089 | `src/cryptography/hashing/verification.rs` | 6 | 6 | FC-088 |  | Changed byte fails verification. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-090 — `src/encoding/binary/base64.rs`



**Proposed interface:** `decode_base64(text: &str, edition: &EncodingEdition, budget: &mut WorkBudget) -> Result<Vec<u8>, RepresentationError>`

**Implementation change:** Validate alphabet, padding and edition; reserve decoded output.

**Inherited dependency routing:**

| FC-090 | `src/encoding/binary/base64.rs` | 2 | 2 | FC-049 |  | Reject noncanonical padding in strict mode. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-091 — `src/encoding/binary/hexadecimal.rs`



**Proposed interface:** `decode_hex(text: &str, budget: &mut WorkBudget) -> Result<Vec<u8>, RepresentationError>`

**Implementation change:** Reject invalid characters and odd length; reserve output before decoding.

**Inherited dependency routing:**

| FC-091 | `src/encoding/binary/hexadecimal.rs` | 2 | 2 | FC-049 |  | 00ff round trips exactly. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-092 — `src/encoding/canonical/decimal.rs`



**Proposed interface:** `encode_decimal(value: &Decimal, edition: &EncodingEdition, budget: &mut WorkBudget) -> Result<String, RepresentationError>`

**Implementation change:** Delegate to FC-005 canonical decimal representation; preserve edition.

**Inherited dependency routing:**

| FC-092 | `src/encoding/canonical/decimal.rs` | 4 | 4 | FC-005 |  | Equivalent decimals encode equally under value canonical scheme. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-093 — `src/encoding/canonical/integer.rs`



**Proposed interface:** `encode_integer(value: &BigInt, edition: &EncodingEdition, budget: &mut WorkBudget) -> Result<String, RepresentationError>`

**Implementation change:** Render exact integer with checked output size and canonical sign.

**Inherited dependency routing:**

| FC-093 | `src/encoding/canonical/integer.rs` | 3 | 3 | FC-007 |  | Negative one differs from positive one. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-094 — `src/encoding/canonical/ordering.rs`



**Proposed interface:** `compare_canonical_keys(a: &str, b: &str, edition: &EncodingEdition) -> Result<Ordering, RepresentationError>`

**Implementation change:** Compare keys by declared canonical ordering, not locale collation.

**Inherited dependency routing:**

| FC-094 | `src/encoding/canonical/ordering.rs` | 2 | 2 | FC-052 |  | Input permutation gives identical order. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-095 — `src/encoding/canonical/text.rs`



**Proposed interface:** `encode_text(text: &str, edition: &EncodingEdition, budget: &mut WorkBudget) -> Result<Vec<u8>, RepresentationError>`

**Implementation change:** Validate text encoding and normalization policy; preserve historical bytes.

**Inherited dependency routing:**

| FC-095 | `src/encoding/canonical/text.rs` | 2 | 2 | FC-049 |  | Distinct composed and decomposed forms remain distinct unless policy explicitly normalizes. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-096 — `src/encoding/structured/extraction.rs`



**Proposed interface:** `extract_field<'a>(object: &'a StructuredValue, key: &str) -> Result<Presence<&'a StructuredValue>, ValidationError>`

**Implementation change:** Borrow field from validated object; distinguish missing and null.

**Inherited dependency routing:**

| FC-096 | `src/encoding/structured/extraction.rs` | 4 | 4 | FC-097 |  | Malformed amount cannot become zero. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-097 — `src/encoding/structured/presence.rs`



**Proposed interface:** `require_present<T>(value: Presence<T>) -> Result<T, ValidationError>`

**Implementation change:** Reject missing and null when required; do not manufacture default.

**Inherited dependency routing:**

| FC-097 | `src/encoding/structured/presence.rs` | 3 | 3 | FC-067 |  | Missing field differs from explicit null. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-098 — `src/encoding/structured/validation.rs`



**Proposed interface:** `validate_structure(value: &StructuredValue, schema: &ValueSchema, budget: &mut WorkBudget) -> Result<(), ValidationError>`

**Implementation change:** Validate schema and depth under budget; reject duplicate keys before collapse at Wire boundary.

**Inherited dependency routing:**

| FC-098 | `src/encoding/structured/validation.rs` | 5 | 5 | FC-096 |  | Duplicate amount keys rejected. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-099 — `src/validation/numeric.rs`



**Proposed interface:** `validate_numeric(value: &Decimal, policy: &NumericPolicy, budget: &mut WorkBudget) -> Result<(), ValidationError>`

**Implementation change:** Validate exact numeric policy without clamping or implicit rounding.

**Inherited dependency routing:**

| FC-099 | `src/validation/numeric.rs` | 4 | 4 | FC-013 |  | Large valid amount accepted within resource budget. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-100 — `src/validation/presence.rs`



**Proposed interface:** `validate_presence<T>(value: &Presence<T>, policy: &PresencePolicy) -> Result<(), ValidationError>`

**Implementation change:** Apply explicit presence policy without converting null to zero.

**Inherited dependency routing:**

| FC-100 | `src/validation/presence.rs` | 3 | 3 | FC-067 |  | Absent required amount rejected. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-101 — `src/validation/range.rs`



**Proposed interface:** `validate_range<T: Ord>(value: &T, bounds: &Bounds<T>) -> Result<(), ValidationError>`

**Implementation change:** Check inclusive and exclusive endpoints under qualified ordering.

**Inherited dependency routing:**

| FC-101 | `src/validation/range.rs` | 4 | 4 | FC-065 |  | Upper endpoint excluded for half-open interval. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-102 — `src/validation/resource_budget.rs`



**Proposed interface:** `WorkBudget::charge(&mut self, cost: WorkCost) -> Result<(), ResourceError>`

**Implementation change:** Charge checked counters atomically; failed charge leaves budget unchanged; qualify child reservations.

**Inherited dependency routing:**

| FC-102 | `src/validation/resource_budget.rs` | 2 | 2 | FC-050 |  | Exhausted budget returns failure not truncated result. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-103 — `src/validation/text.rs`



**Proposed interface:** `validate_text(text: &str, policy: &TextPolicy, budget: &mut WorkBudget) -> Result<(), ValidationError>`

**Implementation change:** Validate text grammar and size under caller policy; avoid leaking raw sensitive text.

**Inherited dependency routing:**

| FC-103 | `src/validation/text.rs` | 2 | 2 | FC-049 |  | Unexpected trailing character rejected. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.
