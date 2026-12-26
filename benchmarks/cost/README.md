# Solver cost

Run from the repository root on Linux with Caladan installed.

```sh
PYTHONPATH=src python -m benchmarks.cost.run > cost.csv
```

Each row runs in a fresh process with OpenBLAS, MKL and OpenMP limited to one
thread before import. The three wall times in milliseconds follow one warmup.
Peak resident memory in MiB covers the entire process through the timed calls,
including imports and setup. The finite solve reuses a coupling matrix.
Assembly contributes to its memory high water mark but is outside the timer.
The reference calculation follows the memory measurement. These timings vary
with hardware and machine load and have no CI pass limit.

## Report a performance regression

Compare a known-good revision with the candidate on the same Linux machine,
with the same Python, NumPy and SciPy versions and BLAS implementation. Give
each checkout its own virtual environment and use its own editable install
from the [contributor setup](../../CONTRIBUTING.md#set-up-a-checkout). Run the
following from the root of each checkout, setting `label` and `report_dir`
to distinct names and a shared directory outside the checkouts. This runs
only the existing 16-section finite-cavity case, not the full cost study.

```sh
label=baseline  # candidate in the second checkout
report_dir=/tmp/caladan-cost-report
mkdir -p "$report_dir"
export OPENBLAS_NUM_THREADS=1 MKL_NUM_THREADS=1 OMP_NUM_THREADS=1
{
  git rev-parse HEAD
  git status --short
  uname -sr
  grep -m1 'model name' /proc/cpuinfo
  python -c 'import platform, caladan, numpy, scipy; print(platform.python_version(), caladan.__version__, numpy.__version__, scipy.__version__); print(caladan.__file__); numpy.show_config()'
  printf 'OPENBLAS_NUM_THREADS=%s MKL_NUM_THREADS=%s OMP_NUM_THREADS=%s\n' "$OPENBLAS_NUM_THREADS" "$MKL_NUM_THREADS" "$OMP_NUM_THREADS"
} > "$report_dir/$label.txt"
python -m benchmarks.cost.run 10 16 16 1 0 > "$report_dir/$label.csv"
```

The case uses cutoff 10, order 16, 16 sections, one mode and single scattering.
The positional command emits one CSV row (no header) with the same columns as
[main.csv](main.csv). It runs a warmup and three timed solves and reports peak
resident memory in MiB from that fresh process.

Before comparing the median of `ms1`, `ms2` and `ms3`, compare the six case
columns and confirm that each run passed the resolved-mode check and has
`overlap > 0.99` with its 48-section reference. Compare `power_loss_per_m`
as well: a changed loss or reference mode may mean the revisions solved
different physics rather than the same problem more slowly. If the mode
identity is ambiguous, report that uncertainty rather than a speed ratio.
Repeat the pair under similarly idle conditions and attach the CSV rows,
metadata, revisions, thread settings and any local diff to the issue. Describe
the expected and observed times and memory; do not treat a single noisy timing
as a regression.

For example, two fresh runs at the same revision `b390d1a` on an AMD EPYC
7763 (Python 3.12.16, NumPy 2.3.5, SciPy 1.17.0, one thread) returned:

| Run | Three times (ms) | Peak MiB | Overlap | Power loss (1/m) |
|---|---|---:|---:|---:|
| Baseline | 21.649, 16.844, 22.869 | 68.79 | 0.999996 | 12318.7105 |
| Repeat | 16.775, 18.786, 35.391 | 68.52 | 0.999996 | 12318.7105 |

The identical case, loss and reference overlap support the same-mode
comparison; the time spread alone does not establish a regression.

## Recorded runs

- [main.csv](main.csv) uses a09ea18. [pr189.csv](pr189.csv) uses e24e1c1
  from [#189](https://github.com/oakb1ack/caladan/pull/189). To reproduce
  that run, point PYTHONPATH at the absolute path to that checkout's src
  directory while running the same script here. The script adds rows with
  repeated=1 when the solver supports repeated scattering.
- Intel Core Ultra 5 225F, Linux 7.0.0-56-generic, CPython 3.14.4,
  Caladan 0.1.0, NumPy 2.5.5, SciPy 1.18.1, OpenBLAS.
- [Liang 2012 ET stack](../liang_2012/device.py), fundamental guided mode,
  reflections enabled. Explicit cutoffs omit extrapolation. The square cavity
  has 70 µm sides, open edges and no added detuning or loss. The shift is the
  lowest frequency periodic mode's (δ − iα)L with amplitude loss α. The CSV
  reports **power loss** in inverse metres. Zero sections and count mark assembly.
- The finite solver uses seed 0 and eigensolver tolerance 1e-11, with a 1e-3
  preliminary search for repeated roots. Compare the nearest mode from the last timed call
  across requested counts. It must be resolved and have squared normalized
  field overlap above 0.99 with the 48-section solution on the solver's common
  14 × 14 grid. For the last timed assembly, compare the four periodic amplitudes against
  cutoff 10 and order 16 within each scattering model. The squared overlap
  between the two scattering models' reference modes must also exceed 0.99.
  This checks mode identity. Convergence of the loss requires separate study.

## Choosing a refinement

On main, median time for one mode rose from 6.1 to 21.4 to 50.0 ms at 16,
32 and 48 sections per side. Peak memory rose from 89 to 107 MiB. Power loss
changed by 74 then 14 /m. Start at 32 for this cavity and check at 48.
At 32 sections asking for four modes took 293 ms, including the search for
repeated eigenvalues. Use the single-mode timing only for an isolated target.

With repeated scattering in #189, median assembly took 253, 780 and 1839 ms
at cutoffs 5, 10 and 15 with order 16. Peak memory rose from 100 to 193 MiB.
Raising order from 16 to 24 at cutoff 10 changed power loss by less than
0.01%, while increasing cutoff from 10 to 15 changed it by about 9%.
Refine the cutoff first for this example. Reuse the assembled matrix across
cavity sizes when the vertical stack and unit cell stay fixed.
