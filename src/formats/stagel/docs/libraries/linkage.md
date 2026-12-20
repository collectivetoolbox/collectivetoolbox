# EM3 Standard Library: Record Linking & Explainable Entity Resolution (`std/linkage`)

See [`../em3.md`](../em3.md) for the core EM3 language specification and [`./validation-and-patches.md`](./validation-and-patches.md) for normalization policies.

Enterprise data integration routinely links records across legacy ERPs, CRMs, and spreadsheets where identifiers are missing, mistyped, or conflicting. `std/linkage` keeps **probabilistic candidate matching** strictly separate from EM3's exact value equality (`==`), established entity identity (`sameEntity`), and pinned semantic equivalence (`equivalentAt`):

## 1. Candidate Blocking & Missing-Value-Aware Evidence Scoring
- **Declarative `link` macro DSL (`std/linkage`)**:
  - Separates deterministic **candidate blocking** (`block { ... }` indexing keys to avoid quadratic `O(N^2)` cross-products) from **weighted supporting & conflicting evidence rules** (`compare { ... }`):
    ```text
    link CustomerMatch over Customer, LegacyCustomer {
        block {
            normalizePostcode(&left.postcode) == normalizePostcode(&right.postcode);
        }
        compare {
            exact(&left.taxId, &right.taxId) weight 80 conflictWeight -90;
            similarName(&left.name, &right.name) weight 25;
            similarAddress(&left.address, &right.address) weight 20;
            exact(&left.email, &right.email) weight 30;
        }
    }
    ```
- **Built-in deterministic comparators**: Unicode-normalized edit distance (Levenshtein / Jaro-Winkler), token/n-gram similarity, phonetic keys, structured address/phone comparison, and deterministic tie-breaking.
- **Missing values never count as positive matches**: Built-in comparators are `option` / `Cell` / blank-aware—two records both lacking a tax ID or email contribute **zero** positive evidence rather than matching on `none == none` or `"" == ""`, while two present, non-equal tax IDs emit explicit **conflicting** evidence.

## 2. Explainable `MatchCandidate` & Workspace Review Queues
Rather than returning an opaque boolean or float, candidate evaluation returns structured evidence:
```text
struct MatchCandidate/<L, R> {
    L $left;
    R $right;
    MatchScore $score;
    Evidence[] $supporting;
    Evidence[] $conflicting;
}
```
- Supports deterministic `OneToOne` (bipartite maximum-weight assignment), `ManyToOne`, and threshold-banded routing (`routeCandidates(..., autoConfirmAt: ..., reviewAt: ...)` -> `LinkRouting/<L, R> { ConfirmedMatch/<L, R>[] $confirmed; MatchCandidate/<L, R>[] $humanReview; L[] $unmatchedLeft; R[] $unmatchedRight; }`, where each `ConfirmedMatch/<L, R> { L $left; R $right; MatchScore $score; }` pairs both source and target domain identities explicitly so downstream updates target `$match.right`), rendering `HumanReview` candidates directly as interactive workspace cards displaying supporting and conflicting field evidence side by side.

## 3. Non-Transitivity & Reversible Append-Only Entity Merges
1. **Probable similarity is never implicitly transitive**: `A` probably matching `B` and `B` probably matching `C` never automatically merges `A` and `C`; multi-record clusters surface conflicting pairwise edges explicitly for review.
2. **Distinct graph relationships & reversible merges**: `ProposedMatch`, `ConfirmedMatch`, `RejectedMatch` (suppressing repeat false-positive prompts on subsequent imports), and `MergedEntity` are recorded as distinct append-only graph statements while preserving the original source `Node`s untouched—so a mistaken entity merge can always be superseded (`Dc 591 "Supersedes"` / `Dc 592 "Retracts"`) with full historical auditability and zero loss of source provenance.
