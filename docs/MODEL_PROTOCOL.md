# Model research and verification protocol

## Model record
Stable domain ID, model version, question and observable consequence; equations or transition rules; units and parameter ranges; initial conditions; boundary forcing and conservation; empirical/source provenance and license; explicit simplifications; alternatives; inputs/outputs and time cadence; uncertainty and failure modes; acceptance tests and cost.

Separate verification (implementation matches specified rules), validation (model plausibly represents the intended behavior), and playtest (experience is interesting and intelligible). A passing test does not establish empirical realism. Synthetic fixtures are not calibration data. Do not claim predictive accuracy without external validation. Source real-world research as needed during the specific domain campaign, not as a pretext for delaying the first experiment.

## Evidence
Unit invariants, transactional failure cases, deterministic replay, integration scenarios with cause IDs, matched-seed counterfactuals, multiple-seed distributions, stress runs, save/resume, performance at representative scale. For physical models use mass/energy balances with documented error tolerances. For institutional/behavioral models separate normative rules, empirical assumptions, and agent beliefs. Avoid stereotypes and arbitrary universal claims. Media claims are not ground truth; adjudication does not read privileged simulation state.

Record exact revision, command, toolchain, configuration, seed, run/CI link and actual outputs in docs/evidence/<campaign>/ or durable machine-readable artifacts. Do not commit transient massive logs or proprietary data. Record failed and inconclusive tests; distinguish technical and subjective acceptance. No paid sources or asset purchases without explicit approval.

## Cross-domain gate
A coupling needs units, an authoritative owner, timing/order, error policy, bounded effects and a test showing both causal propagation and unchanged unrelated state. Detect feedback loops via multi-day runs, not arbitrary suppression. A stable model need not converge to equilibrium; it must not explode due to bugs or untracked resources.
