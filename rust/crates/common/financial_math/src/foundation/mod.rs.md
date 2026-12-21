<!-- Src Foundation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src foundation module surface and declared child composition, including `calculation.rs`, `calculation_capabilities.rs`, `calculation_constraints.rs`, `calculation_context.rs`, `calculation_limitations.rs`, `calculation_method.rs`, `calculation_policy.rs`, `calculation_request.rs`, `calculation_result.rs`, `calculation_status.rs`, `calculation_version.rs`. The pinned owner design declares `src/foundation/mod.rs` at line 375.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `calculation`, `calculation_capabilities`, `calculation_constraints`, `calculation_context`, `calculation_limitations`, `calculation_method`, `calculation_policy`, `calculation_request`, `calculation_result`, `calculation_status`, `calculation_version`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Keep the previously verified interfaces `calculation.rs`, `calculation_capabilities.rs`, `calculation_constraints.rs`, `calculation_context.rs`, `calculation_limitations.rs`, `calculation_method.rs`, `calculation_policy.rs`, `calculation_request.rs`, `calculation_result.rs`, `calculation_status.rs`, `calculation_version.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
Qualified inputs and approved method definitions
   ↓
Src Foundation composition boundary
   ↓
Pure numerical calculation
~~~

# Scalability

No semantic limit is imposed on valid foundation records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by qualified method and precision edition, typed operand and original input position. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use exact Common numeric values and checked math; never make network or clock calls for pure math.

# Errors

Use typed MissingOperand / IncompatibleUnit / PrecisionUnsupported / Overflow outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `request_ref`, `method_id`, `version`, `policy_ref`, `qualification`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Exact operands and time conventions (NotRun). 100 basis points encode exactly as fraction 1/100. Distinguish a missing rate from explicit zero and distinguish Common Money USD10 from ZWG10. Exact date comparison uses pinned Calendar basis: absent day-count convention cannot silently become a month or a 365-day year. Unsupported intermediate precision returns typed PrecisionUnsupported and never publishes a rounded result as exact. Exercise the composition with the verified neighboring interfaces `calculation.rs`, `calculation_capabilities.rs`, `calculation_constraints.rs`, `calculation_context.rs`, `calculation_limitations.rs`, `calculation_method.rs`, `calculation_policy.rs`, `calculation_request.rs`, `calculation_result.rs`, `calculation_status.rs`, `calculation_version.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
