# Strongly log-concave counterexamples to Mansanarez, Poly and Swan's cumulant nonvanishing assertion

**Authors:** Haobo Ma, Wenlin Zhang

The nonvanishing assertion in Mansanarez, Poly and Swan's Derivatives of entropy and the MMSE conjecture (arXiv:2311.04831v2, Remark 3.31, p. 24) fails for symmetric, strongly log-concave analytic densities with a_10=0 and a_6,a_8<0. A quartic equation gives this cancellation for a three-point law. Gaussian smoothing and variance normalization preserve these relations. We compute the exact least log-curvature of the smoothed density and give the sharp threshold for strong log-concavity in this family.

- PDF: [frozen public file](paper.pdf)
- DOI: [https://doi.org/10.5281/zenodo.25318348](https://doi.org/10.5281/zenodo.25318348)
- Concept DOI: [https://doi.org/10.5281/zenodo.25318347](https://doi.org/10.5281/zenodo.25318347)
- License: CC-BY-4.0
- Version: 2
- Mathesis record: [mps-cumulant-coefficient-nonvanishing](https://mathesis-omega-research.apps.chrono-ai.fun/papers/mps-cumulant-coefficient-nonvanishing?version=2)

## How to cite

Haobo Ma, Wenlin Zhang (2026). Strongly log-concave counterexamples to Mansanarez, Poly and Swan's cumulant nonvanishing assertion. Mathesis, version 2. https://doi.org/10.5281/zenodo.25318348

## Statement progress

| Statement | Formalization status | Source | Verification basis |
|---|---|---|---|
| Theorem (s1) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/c35f999daa56e6d527be3590ec97a75239f0d052/D5/S3/Analytic/MomentMinors/MansanarezPolySwanCumulantNonvanishingRefutation.lean#L721) | No public receipt |
| Corollary (s2) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/c35f999daa56e6d527be3590ec97a75239f0d052/D5/S3/Analytic/MomentMinors/MansanarezPolySwanCumulantNonvanishingRefutation.lean#L721) | No public receipt |
| Theorem (s3) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/c35f999daa56e6d527be3590ec97a75239f0d052/D5/S3/Analytic/MomentMinors/MansanarezPolySwanCumulantNonvanishingRefutation.lean#L721) | No public receipt |

## Prove a result from this paper

For a ready paper-owned target, read its statement, mathematical value and source in `lean/targets.json`, then the exact proposition in `lean/targets/TARGET_ID/Target.lean`. In GitHub's browser editor, edit `lean/proofs/TARGET_ID/Solution.lean` and optional helpers under `lean/proofs/TARGET_ID/Modules/`, then open one target per pull request. Read the **Mathesis paper proof** check on that revision. This route needs no local Rust or Lean build, NyxID API token or shared-request registration. See [CONTRIBUTING.md](CONTRIBUTING.md) for the proof declaration, optional local setup and other contribution routes.

Mathesis aggregates paper targets and existing shared requests in one task pool and leaderboard, preserving original proof evidence and existing credit eligibility. Original paper authors and proof contributors remain separate; `formalization/nodes.json` retains the projected statement evidence and attribution. If this repository has no ready paper-owned target, follow the target's linked action in the Mathesis task pool.
