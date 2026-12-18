# Cumulant nonvanishing counterexample

The note proves that a symmetric three-point law has a_6<0, a_8<0 and a_10=0. The cancellation extends to variance-one Gaussian mixtures with strictly positive analytic densities. The least log-curvature gives the exact threshold for strong log-concavity in the smoothed family. The posing source is Mansanarez, Poly and Swan, arXiv:2311.04831v2, Remark 3.31, p. 24.

Build the PDF with Tectonic 0.17.0:

```sh
tectonic --untrusted note.tex
```

Alternatively use `pdflatex note.tex` twice. The bibliography is included in the LaTeX source. No external figures or bibliography files are needed.

The finite algebraic calculation uses only Rust's standard library:

```sh
rustc --edition 2021 verify.rs -o verify
./verify > verification.txt
```

The program computes the recurrence exactly from R_2 through R_11, extracts a_6, a_8 and a_10, derives cumulants through order 8, and checks the quartic identity and rational endpoint signs. Coefficients are signed integers; polynomial terms are stored as sorted lists of variable indices. The recurrence is accumulated at twice its value before division by two, preserving exact integer arithmetic. The prescribed finite range fits in i128.

The SHA-256 of the UTF-8 output `verification.txt` is:

```
026774b25ddd522838bba1c4fcc26133446236bf6914144e3240420fbe3e8b92
```

The pinned Lean declaration `result` refutes the universal assertion. Its `MPSProbe.counterexample` helper gives the finite-support law and signs. The note gives written proofs of moment determinacy, root existence and strict signs for the parameterized three-point law, the Gaussian mixture and its curvature threshold, and nonvanishing outside a countable set of ternary parameters.

The source archive contains `note.tex`, `verify.rs`, `metadata.json` and this README. The separate PDF is the typeset note. The license is Creative Commons Attribution 4.0 International (CC BY 4.0): https://creativecommons.org/licenses/by/4.0/.
