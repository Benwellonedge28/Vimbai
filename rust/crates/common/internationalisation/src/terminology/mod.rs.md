## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet.

# terminology/

Design only. None of these Rust files exists and every test is **NotRun**. One page covers the whole folder, because the files share one term
record and one lookup. It follows sections 48 and 49 of [INTERNATIONALISATION-DESIGN.md](../../INTERNATIONALISATION-DESIGN.md).

## Purpose and scope

Give the right word for a financial idea in a language, a country and an accounting framework. The idea is named by a stable key such as
`accounting.asset`. The word is only a label.

Accounting, Taxation and the other owners decide what the ideas mean. Sentences belong to `messages/` and `translations/`.

## Files

| File | Responsibility |
| --- | --- |
| `mod.rs` | Declares the folder's public types. No logic |
| `identifier.rs` | `TermId`: one term in one edition |
| `concept_reference.rs` | The owner's key for the idea. This crate checks its shape, not its meaning |
| `term.rs` | A term: concept, language, label, usage and review status |
| `definition.rs` | A plain explanation of the term, with its source |
| `registry.rs` | A fixed, versioned set of terms, looked up by concept and language |
| `synonyms.rs` | Other words for the same idea. Used when searching, never shown in place of the approved word |
| `abbreviations.rs` | Short forms, each tied to one language and context, because "PV" has several meanings |
| `usage.rs` | Where a term may be used: report heading, form label, informal text |
| `grammatical_metadata.rs` | Gender, noun class, plural and case forms, as data for `grammar/` |
| `contexts/mod.rs` | The shared rule for choosing a term by context |
| `contexts/accounting.rs`, `finance.rs`, `taxation.rs`, `banking.rs`, `insurance.rs`, `pensions.rs`, `investment.rs`, `treasury.rs`, `commerce.rs` | Which concept keys and usages belong to that subject. No financial rules |
| `contexts/general.rs` | Terms that belong to no single subject |
| `resolution/mod.rs` | Finds a term, using the four files below in order |
| `resolution/language.rs` | Matches the language and script asked for |
| `resolution/jurisdiction_reference.rs` | Prefers the wording of the country named by the caller |
| `resolution/framework_reference.rs` | Prefers the wording of the accounting framework named by the caller |
| `resolution/fallback.rs` | The declared order to try when there is no exact match |
| `verification/mod.rs` | Runs the checks below before an edition can be used |
| `verification/review_status.rs` | Draft, machine-assisted, language reviewed, specialist reviewed, approved, withdrawn |
| `verification/consistency.rs` | Finds two approved words for one idea in the same context, and one word used for two ideas |
| `verification/provenance.rs` | Who supplied and reviewed the term, and its licence |

## Interface (names provisional)

`resolve_term(registry, concept, request, budget) -> Result<ResolvedTerm, TerminologyError>`

The request names the language, and may name a country, a framework, a context and a usage. The result holds the label, the term used, its review
status, the registry edition and each fallback step taken.

## Rules

- The choice of word never changes an amount, an account or a posted entry.
- A fallback is always reported. A different framework's word is used only if the caller allowed it, since similar words can mean different things.
- A machine-assisted or draft term is returned only when the caller accepts that status, and is marked.
- Two equally good matches are an error, not a choice by order.
- An edition never changes once published. An old report names its edition and still shows the same words.

Errors: `UnknownConcept`, `NoTerm`, `Ambiguous`, `NotApproved`, `EditionUnavailable`, `FallbackCycle`, `BudgetExhausted`.

## Needs first

`locales/`, `identifiers/`, `versioning/`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| TRM-01 | `accounting.asset` in English | "Asset", no fallback |
| TRM-02 | A concept with no Shona term, English allowed as fallback | the English label, fallback reported |
| TRM-03 | The same, fallback not allowed | `NoTerm` |
| TRM-04 | A framework with its own word for revenue | that framework's word |
| TRM-05 | "PV" with no context | `Ambiguous` |
| TRM-06 | Only a machine-assisted term, approved words required | `NotApproved` |
| TRM-07 | A 2026 report opened after a 2030 edition | the 2026 words |
| TRM-08 | Fallback A to B to A | `FallbackCycle` |
| TRM-09 | Two approved words for one idea and context | the edition is refused |
