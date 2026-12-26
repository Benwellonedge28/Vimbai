# Intelligence: `src/intelligence`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

Receiving suggestions from Vimbai's intelligence and turning accepted ones into ordinary operations. `platform/intelligence` has no code.

## Files

| File | What it does |
| --- | --- |
| `intelligence_contract.rs` | What may be asked, and the form of the answer. |
| `intelligence_context.rs` | What data the question may use, limited to what the person may see. |
| `observation_binding.rs` | "This looks unusual", with the records it is about. |
| `recommendation_binding.rs` | "You could do this", as a named operation with its input filled in. |
| `inference_binding.rs` | A value worked out, with model revision and certainty. |
| `explanation_binding.rs` | Why, in plain words, with the figures used. |
| `recommendation_review.rs` | A person accepts, changes or refuses. |
| `approved_action_binding.rs` | Runs an accepted suggestion as an ordinary command. |
| `multimodal_result_binding.rs` | Readings from pictures and speech, through `documents/processing`. |
| `evidence_linkage.rs` | Joins the suggestion, the decision and the result. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- A suggestion has no authority. Accepting it uses the person's own.
- Every suggestion can be ignored, and nothing depends on it.
- A suggestion made on old figures is checked again when accepted.
- The person sees that a value was suggested, not only what it is.
- A rule may accept suggestions only if someone approved that rule, with limits.

## Errors

`SuggestionOutdated`, `NoExplanation`, `BelowCertainty`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| INT-01 | Suggested category accepted | Ordinary entry, with the suggestion linked |
| INT-02 | Balance changed since the suggestion | `SuggestionOutdated` |
| INT-03 | Suggestion names a record the person may not see | Not shown |
