# M0 UniKey compatibility corpus

`generate_corpus.py` builds a deterministic synthetic corpus of Telex and VNI key sequences, classifies every case as `compat` before running, deduplicates by `(method, options, keys, classification)`, and fills expected outputs and per-key steps from a pinned reference oracle CLI.

## Run

```bash
python3 src/ukeyrs/tools/golden/generate_corpus.py \
  --oracle /path/to/reference-oracle
```

The oracle CLI is not stored in this repository. It must be built from the pinned X-UniKey 1.0.4 source outside the repository and accepts batch lines:

```text
method<TAB>modern<TAB>free<TAB>spell<TAB>auto_restore<TAB>viet_key<TAB>key_codepoints_csv
```

Each line returns two tab-separated hexadecimal UTF-8 fields: final text and comma-separated per-key step snapshots.

Without `--oracle`, the script still writes the deterministic inputs and summary with `expected: null` and `expected_source: "pending_reference_oracle"`, and exits successfully.

## Outputs

- Public fixture: `src/ukeyrs/tools/golden/fixtures/m0-corpus.json` (synthetic data only).
- Internal evidence: `docs/project/business/evidence/m0/corpus/corpus-cases.json` and `docs/project/business/evidence/m0/corpus-summary.json` (ignored by git).

The public fixture records case ids, groups, typing method, options, keys (`"BS"` means Backspace), classification, expected final text and steps, plus input/expected SHA-256 hashes and oracle provenance.
