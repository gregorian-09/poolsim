# Pool Leak And Long-Held Connection Diagnosis

`poolsim diagnose leak` analyzes time-ordered application-pool telemetry for two patterns:

- active connections rise while request rate stays steady and idle connections fall;
- p95 connection checkout duration meets a workload-specific threshold while requests are waiting.

The report identifies evidence consistent with a leak or long-held checkout. It cannot prove a code leak, inspect application code, or replace pool instrumentation.

## CLI

Run the checked-in example:

```bash
cargo run -p poolsim-cli -- --format json diagnose leak \
  --config docs/fixtures/leak-diagnosis.json
```

Use `--format table`, `json`, `csv`, or `html`. Exit codes are `0` for healthy findings and non-blocking suspicions by default, `2` for high-risk leak-pressure or long-held findings, and `3` for `needs-review` or medium-risk leak suspicions when `--warn-exit` is set. Invalid input returns the normal CLI error exit code `1`.

## Input contract

The JSON input is a `poolsim_core::leak_diagnosis::LeakDiagnosisInput`. It contains one pool's ordered `samples`, an optional `max_pool_size`, and an optional `policy`.

Each sample requires a timestamp in Unix seconds, active connection count, and idle connection count. Add request rate, waiter count, cumulative timeout count, and p95 checkout duration when the pool exporter provides them. The capture must contain 3 to 10,000 samples with strictly increasing timestamps. A supplied pool ceiling must be positive and must not be lower than any sample's active-plus-idle count.

The default policy treats range-to-mean request-rate variation up to 10% as approximately stable and requires at least 2 additional active connections for leak-like growth. The active count must rise in at least half of adjacent sample intervals, rounded up, and the first-to-last idle count must fall. `long_held_threshold_ms` is optional because acceptable checkout duration depends on the workload. If configured, every sample should include `connection_usage_p95_ms` for a complete long-held assessment.

The checked-in input fixture is [`fixtures/leak-diagnosis.json`](fixtures/leak-diagnosis.json), and its schema is [`schemas/leak-diagnosis.schema.json`](schemas/leak-diagnosis.schema.json).

## Decision semantics

| Status | Meaning |
| --- | --- |
| `healthy` | Required request-rate, waiter, and timeout signals are complete and no leak-like or long-held pattern was found. |
| `leak-suspected` | Request rate is stable, active connections grew by the configured minimum across a persistent rising trend, and idle connections fell. |
| `long-held-connections` | A configured p95 checkout threshold was met or exceeded while at least one sample had waiting requests. |
| `leak-and-long-held` | Both patterns were observed. |
| `needs-review` | The window lacks enough signals to classify confidently, or a timeout counter reset prevents interpreting its delta. |

Rising waiters or timeout counts strengthen a leak-like finding and raise its risk. Missing optional signals lower confidence and are reported explicitly. A timeout counter decrease is treated as a reset; Poolsim omits its delta rather than reporting a misleading negative rate.

## Rust API

The core API is `poolsim_core::leak_diagnosis::diagnose_pool_leaks`, which accepts a `LeakDiagnosisInput` and returns a `LeakDiagnosisReport` or `PoolsimError` with code `INVALID_POOL_LEAK_DIAGNOSIS` for invalid input.

Public types are `LeakDiagnosisInput`, `LeakDiagnosisPolicy`, `LeakTelemetrySample`, `LeakDiagnosisStatus`, `LeakDiagnosisFinding`, and `LeakDiagnosisReport`. `LeakDiagnosisInput::new`, `LeakDiagnosisInput::with_max_pool_size`, and `LeakDiagnosisInput::with_policy` construct the request. Build samples with `LeakTelemetrySample::new` and add optional request-rate, waiter, timeout, and usage-time signals through its `with_*` methods. Start policies with `LeakDiagnosisPolicy::default` and use its builders to set thresholds.

```rust
use poolsim_core::leak_diagnosis::{
    diagnose_pool_leaks, LeakDiagnosisInput, LeakTelemetrySample,
};
use poolsim_core::error::PoolsimError;

fn main() -> Result<(), PoolsimError> {
let samples = vec![
    LeakTelemetrySample::new(1_785_600_000, 2, 8)
        .with_waiting_requests(0)
        .with_timeout_count(0)
        .with_request_rate_per_second(100.0),
    LeakTelemetrySample::new(1_785_600_060, 5, 5)
        .with_waiting_requests(1)
        .with_timeout_count(1)
        .with_request_rate_per_second(102.0),
    LeakTelemetrySample::new(1_785_600_120, 8, 2)
        .with_waiting_requests(3)
        .with_timeout_count(4)
        .with_request_rate_per_second(101.0),
];
let report = diagnose_pool_leaks(&LeakDiagnosisInput::new(samples).with_max_pool_size(10))?;
assert_eq!(
    report.status,
    poolsim_core::leak_diagnosis::LeakDiagnosisStatus::LeakSuspected
);
Ok(())
}
```

## REST API

`POST /v1/diagnose/leak` accepts the same JSON input as the CLI and returns a `LeakDiagnosisReport` through `poolsim_web::routes::diagnose::leak_handler`. Invalid JSON uses the standard web error response; invalid diagnostic data is returned through the shared `PoolsimError` mapping.

```bash
curl -s \
  -X POST http://127.0.0.1:8080/v1/diagnose/leak \
  -H 'content-type: application/json' \
  --data @docs/fixtures/leak-diagnosis.json
```

## Interpreting findings

Treat `LEAK_LIKE_GROWTH` and `LEAK_PRESSURE_PATTERN` as investigation prompts. Check checkout/checkin or acquire/release instrumentation, transaction age, cancellation behavior, and cleanup on error paths. A long-held checkout can resemble a leak in pool gauges, so inspect whether a connection is eventually returned before changing pool size.

Use aligned observations from the same service and pool. Do not combine counters from multiple replicas unless the request rate and pool gauges are aggregated over the same scope. The analyzer does not infer causality from query text, identify a specific framework bug, or recommend an automatic pool-size change.
