# Workflow domain boundary — revision 74

Source: rust/crates/domains/workflow/WORKFLOW-DESIGN.md, pinned commit ba0466dca2a0e33d60f482d6bab25210bc2128e7. Full continuation retrieval: 104491 characters; selected relevant passages evaluated. Evidence: section 16 deterministic process routing; configurable approval thresholds; quorum approvals; deterministic fork-and-join processing; external actions may be nondeterministic and their authoritative results must be recorded as evidence.

| Capability | Owner / disposition | Acceptance criterion |
|---|---|---|
| Quorum | Workflow; no Calculations module | 3/5 = 60%; eligibility and duplicate voters resolved by Workflow; empty eligible set is not automatic approval |
| Threshold | Workflow policy; Common exact comparison | 10000 equals 10000; inclusive/exclusive comparison explicitly supplied; currencies compatible |
| Required count | Workflow composition using Common arithmetic | ceil(5 × 0.6)=3 only for supplied at-least policy; no universal threshold |
| Progress | Workflow semantics, Common arithmetic | 8/10=80%; empty population undefined; cancelled tasks handled by supplied scope |
| Weighted progress | Common Statistics/Financial Mathematics as applicable | 0.4×1+0.6×0.5=0.7; validate weights and completeness |
| Duration | Calendar and Statistics | mean of 2,4,6 hours=4; timezone and business-calendar semantics supplied; incomplete observations not silently zero |
| Financial action | Existing specialised Calculations only where unique | payroll calculation invoked through authoritative Payroll contract; no approval or execution side effect |
| Fork/join and replay | Workflow/Runtime | numerical results reproducible from supplied immutable inputs; no workflow graph, scheduler or external evidence store in Calculations |

No new package. No generic statistics, date arithmetic, policy evaluator, access control, workflow state or orchestration duplication. Numerical results never imply approval. Preserve all existing algorithms and compatibility until canonical APIs and equivalence are verified; missing APIs block migration rather than permit local fallback. No fixed population limits; explicit resource exhaustion and incomplete results. OVL-116 and OVL-210 remain open. All 49 domain documents have now been retrieved through final continuation; this is not a claim of exhaustive line-by-line semantic review or implementation readiness.
