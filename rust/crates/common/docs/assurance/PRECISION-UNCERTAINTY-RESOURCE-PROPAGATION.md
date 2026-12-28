# Batch 137 — Precision, uncertainty and resource propagation

Archive-based review of Batch 135 lexical inventory and Batch 136 failure model; no fresh repository fetch. Proposed rules, not compiled.

## Candidate binding inventory

| Token | Referencing contracts | Qualification |
|---|---|---|
| `Bounded` | FC-310, FC-311, FC-314, FC-317, FC-324, FC-327, FC-330, FC-331, FC-341, FC-346, `src/numeric/differentiation/scalar.rs`, `src/numeric/optimisation/objective.rs` | Preserve qualified bounds and distinguish statistical confidence from numerical enclosure |
| `BoundedMatrix` | `src/numeric/differentiation/hessian.rs`, `src/numeric/differentiation/jacobian.rs`, `src/numeric/linear_algebra/matrix.rs` | Preserve qualified bounds and distinguish statistical confidence from numerical enclosure |
| `BoundedVector` | `src/numeric/differentiation/gradient.rs` | Preserve qualified bounds and distinguish statistical confidence from numerical enclosure |
| `BudgetExceeded` | FC-046, FC-050 | Shared caller-owned resource accounting; no reset on nested calls |
| `Enclosure` | FC-018, FC-021, FC-023 | Preserve qualified bounds and distinguish statistical confidence from numerical enclosure |
| `Exactness` | FC-012 | Preserve explicit policy edition; validate before computation |
| `Finite` | FC-019 | Preserve explicit policy edition; validate before computation |
| `PrecisionContext` | FC-011, FC-023, FC-314, FC-320, FC-324, FC-327, FC-329, FC-330, FC-331, `src/numeric/differentiation/gradient.rs`, `src/numeric/differentiation/hessian.rs`, `src/numeric/differentiation/jacobian.rs`, `src/numeric/differentiation/scalar.rs`, `src/numeric/linear_algebra/decomposition.rs`, `src/numeric/linear_algebra/matrix.rs`, `src/numeric/linear_algebra/solve.rs`, `src/numeric/optimisation/constraints.rs`, `src/numeric/optimisation/objective.rs` | Preserve explicit policy edition; validate before computation |
| `QuantizationPolicy` | FC-015, FC-016, FC-034, FC-317, FC-398 | Explicit quantum, rounding mode and residual; no implicit denomination |
| `Quantized` | FC-016, FC-034, FC-162, FC-317, FC-398 | Explicit quantum, rounding mode and residual; no implicit denomination |
| `RoundingMode` | FC-015 | Explicit quantum, rounding mode and residual; no implicit denomination |
| `Scale` | FC-001, FC-013, FC-014 | Explicit quantum, rounding mode and residual; no implicit denomination |
| `ScalePolicy` | FC-041 | Explicit quantum, rounding mode and residual; no implicit denomination |
| `Tolerance` | FC-020 | Preserve qualified bounds and distinguish statistical confidence from numerical enclosure |
| `WorkBudget` | FC-001, FC-002, FC-003, FC-004, FC-005, FC-006, FC-008, FC-010, FC-013, FC-016, FC-017, FC-021, FC-022, FC-023, FC-027, FC-028, FC-030, FC-031, FC-032, FC-033, FC-034, FC-035, FC-036, FC-037, FC-038, FC-054, FC-055, FC-057, FC-058, FC-066, FC-068, FC-069, FC-070, FC-071, FC-072, FC-073, FC-080, FC-087, FC-088, FC-090, FC-091, FC-092, FC-093, FC-095, FC-098, FC-099, FC-102, FC-103, FC-106, FC-160, FC-161, FC-162, FC-168, FC-169, FC-170, FC-172, FC-177, FC-179, FC-186, FC-193, FC-203, FC-205, FC-206, FC-209, FC-210, FC-218, FC-223, FC-235, FC-237, FC-241, FC-243, FC-247, FC-249, FC-251, FC-264, FC-266, FC-268, FC-271, FC-273, FC-275, FC-276, FC-278, FC-279, FC-280, FC-283, FC-285, FC-287, FC-288, FC-289, FC-290, FC-291, FC-292, FC-295, FC-297, FC-299, FC-301, FC-303, FC-305, FC-308, FC-310, FC-311, FC-314, FC-317, FC-318, FC-320, FC-322, FC-324, FC-327, FC-329, FC-330, FC-331, FC-334, FC-336, FC-339, FC-341, FC-343, FC-344, FC-346, FC-348, FC-350, FC-352, FC-355, FC-358, FC-359, FC-362, FC-364, FC-366, FC-367, FC-370, FC-372, FC-373, FC-376, FC-377, FC-380, FC-381, FC-382, FC-383, FC-386, FC-387, FC-389, FC-391, FC-393, FC-396, FC-398, FC-400, `src/numeric/differentiation/gradient.rs`, `src/numeric/differentiation/hessian.rs`, `src/numeric/differentiation/jacobian.rs`, `src/numeric/differentiation/scalar.rs`, `src/numeric/linear_algebra/decomposition.rs`, `src/numeric/linear_algebra/matrix.rs`, `src/numeric/linear_algebra/shape.rs`, `src/numeric/linear_algebra/solve.rs`, `src/numeric/optimisation/constraints.rs`, `src/numeric/optimisation/objective.rs`, `src/numeric/optimisation/termination.rs` | Shared caller-owned resource accounting; no reset on nested calls |

## Normative propagation proposal

FC-011 precision context, FC-012 exactness, FC-013 representability, FC-014 scale, FC-015 rounding modes, FC-016 quantization, FC-017 residual, FC-018 enclosure and FC-020 tolerance remain candidate authoritative providers. No new dependency admitted. Context includes policy edition, absolute and relative tolerance with units, rounding mode, target quantum and permitted approximation; validate contradictory requirements. Six-decimal wire boundary is not a universal internal scale. Currency denomination is independent of calculation precision. Accounting selects posting policy; Common does not post.

For exact inputs preserve rational/decimal arithmetic until explicit quantization. For intervals use outward rounding; addition [a,b]+[c,d]=[a+c,b+d], multiplication takes min/max of four endpoint products, division rejects denominator interval containing zero unless a separately qualified extended-domain result is requested. Dependency between uncertain inputs may widen an enclosure; never assume independence. Statistical confidence intervals are not certified arithmetic enclosures. Valuation assumptions and actuarial model uncertainty remain separate evidence. Quantize only when all possible values yield the same rounded result, or return ambiguity/refinement required. Preserve signed residual original minus rounded; no double rounding unless explicit policy requires it.

WorkBudget proposal: caller-owned mutable capability; track work units, allocated/live bytes and peak, evaluations and cancellation. Charge checked arithmetic before work or allocation; reserve child allowance from parent, return only unused reservation, never replenish consumed work. Parallel children receive deterministic reservations and merge usage without double counting; distinguish live-memory release from cumulative work. Wall-clock cancellation is operational and not a reproducible numerical convergence criterion. Budget failure returns typed error, not zero or authoritative partial output. Runtime owns scheduling, Common owns local enforcement. No global mutable budget or arbitrary fixed capacity. Legacy unbudgeted signatures remain compatibility only pending qualification.

## Acceptance and independent reference checks

Python Fraction reference check: 45 intervals, 2025 interval pairs, 18225 sampled product containment assertions passed. This checks the reference formula only, not Rust, outward rounding or all real-valued inputs.

Additional proposed vectors: [2.674,2.676] at two decimals is ambiguous; 1/3 rounded to 0.33 has residual 1/300; denominator [-1,1] rejects ordinary division; parent budget 10 reserving 6 and consuming 4 leaves 6 total available after return; exhausted child cannot report convergence. Test nested/parallel budget accounting, cancellation, precision policy mismatch, signed rounding and historical reproducibility before admission.
