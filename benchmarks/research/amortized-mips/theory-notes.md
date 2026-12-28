# Earlier theoretical observations

These notes collect research directions developed alongside the experiments; they are not claims of novelty or peer-reviewed results.

## Top-k versus support maxima

Given a finite key set, the sum of its k highest inner products is the support function of the convex hull of all k-key subset sums. At a unique maximizing subset its gradient is the sum of those keys, not the individual IDs. The kth score is the difference of successive top-k support sums and need not be convex or concave.

Predicting a perfect top-1 key as a new MIPS query is not sufficient for original top-k recall. With nonnormalized vectors take q=(1,0), winner y=(1,1) and distractors (0,t) for distinct t>2. The original q ranks y first but the mapped query y ranks it last. Even normalized keys can exhibit poor top-k overlap: on a unit circle, place a winner at angle +θ, k−1 true neighbors at −(θ+δ_i), and sufficiently many distractors at θ+ε_j with max δ_i<ε_j<2θ+min δ_i. The distractors are farther from the original q at angle zero but closer to the mapped winner than the true negative-angle neighbors. Assume small positive angles and no wraparound.

For disjoint nonempty lists and distinct exact scores, if h lists contain the k global winners, probing the h lists with highest true support obtains all winners. If b<h, any b-list budget omits at least h−b winners; a support-ranked probe may collect only b winners while another b-list selection gets up to k−h+b. The support-ranked coverage ratio can reach the lower bound b/(k−h+b) (for example k=30,b=1,h=2 gives 1/30). For equal probe costs, a count predictor c_hat has regret against an oracle top-b count selection of at most Σ_{j∈S△S*}|c_j−c_hat_j|, hence at most 2bε under uniform error ε. Unequal costs require a budgeted selection, not just density sorting.

## Safe envelopes from support witnesses

If all stored keys x satisfy ||x||≤R, cached exact supports h(p_i) satisfy, for any λ_i≥0,

`h(q) ≤ Σ λ_i h(p_i) + R ||q−Σ λ_i p_i||.`

Sublinearity plus Cauchy–Schwarz proves the bound. Exact stored witnesses give lower bounds, not safe upper bounds. Deletions/subset filters preserve old support upper bounds, while inserts need new upper bounds; cached witness IDs must be validated for lower bounds under filters. A learned score can guide order without certifying pruning.

## Projection caps and minimax directions

For a projection P and caps ||Px||≤A, ||(I−P)x||≤B, ||x||≤R, the support of the relaxation is

`max {a s+b t : 0≤s≤A, 0≤t≤B, s²+t²≤R²}`,

where a=||Pq||, b=||(I−P)q||. Align each component with its projected query; for more mutually orthogonal blocks, the optimal positive-weight radii are s_i=min(A_i,c a_i), with c chosen for the total radius, unless all caps already fit. Degenerate zero-weight blocks can be set to zero. This is ordinary convex geometry and needs actual outward-rounded bounds before use in pruning.

An unbounded PCA-vs-minimax residual gap arises from N copies of e₁ and one L e₂ in R², N>L². PCA chooses e₁, worst perpendicular residual L. The minimax axis has tan θ=L, giving worst residual L/√(1+L²). Ratio √(1+L²). This is a distinction between average and worst-case residual objectives, not a claim about measured recall.

## Lifted hinge/count

`F_L(q,t) = Σ_{x∈L} max(q·x−t,0)`. It is convex in (q,t); its negative right derivative in t is the strict exceedance count (at ties, the left derivative counts weak exceedance). Secants around a threshold give count bounds by convexity. Details of finite moment limitations and quantitative approximations are in [December 24](2026-12-24-cdf/THEORY.md) and [December 25](2026-12-25-fast/THEORY.md).

## Experimental cautions

The earlier attention experiments used Llama/Yi unnormalized keys, where sparse real support witnesses were promising. They are not comparable with the published Apple or SISAP leaderboard hardware; training scale and query families differed. The original Apple repository's AddNoise expansion before row-wise split is a reason to use independently split base queries for generalization controls, not evidence of invalid published results. Conditional on a heldout augmented row and a random split of T out of M rows, the probability all m−1 siblings also lie in test is the product of (T−j)/(M−j), bounded by (T/M)^(m−1). Actual paper versions and split protocol must be checked before any claim. See [Apple paper](https://arxiv.org/abs/2603.08001) and [Learning Gradients of Homogeneous Functions](https://arxiv.org/abs/2611.01530).
