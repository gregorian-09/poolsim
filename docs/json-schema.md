# JSON Schema

Poolsim ships JSON Schema files for the documented file formats used by the CLI and web examples. These schemas are intended for editor autocomplete, review automation, and CI validation before running capacity checks.

## Schema Files

Available schemas:

- [`schemas/poolsim-config.schema.json`](schemas/poolsim-config.schema.json): single `simulate`, `evaluate`, and `sweep` config object with `workload`, `pool`, and optional `options`.
- [`schemas/batch.schema.json`](schemas/batch.schema.json): batch input accepted as either an array of simulation configs or an object with `requests`.
- [`schemas/scenarios.schema.json`](schemas/scenarios.schema.json): scenario comparison config for `poolsim compare`.
- [`schemas/budget.schema.json`](schemas/budget.schema.json): database connection budget planner config for `poolsim budget`.
- [`schemas/telemetry.schema.json`](schemas/telemetry.schema.json): telemetry recommendation config for `poolsim import telemetry`, `poolsim gate telemetry`, `poolsim guard telemetry`, and `poolsim doctor telemetry`.
- [`schemas/gate-policy.schema.json`](schemas/gate-policy.schema.json): capacity gate policy for `poolsim gate` and `poolsim guard`.
- [`schemas/endpoint-classification.schema.json`](schemas/endpoint-classification.schema.json): endpoint-classification request for `poolsim classify endpoint` and `POST /v1/classify/endpoint`.
- [`schemas/pooler-compatibility.schema.json`](schemas/pooler-compatibility.schema.json): external-pooler compatibility request for `poolsim check pooler` and `POST /v1/check/pooler`.
- [`schemas/pooler-evidence.schema.json`](schemas/pooler-evidence.schema.json): normalized pooler evidence snapshot for `poolsim import pooler-evidence`.
- [`schemas/session-state-compatibility.schema.json`](schemas/session-state-compatibility.schema.json): client-aware session-state compatibility request for `poolsim check session-state` and `POST /v1/check/session-state`.
- [`schemas/serverless-concurrency.schema.json`](schemas/serverless-concurrency.schema.json): serverless concurrency-planning request for `poolsim plan serverless` and `POST /v1/plan/serverless`.
- [`schemas/serverless-lifecycle.schema.json`](schemas/serverless-lifecycle.schema.json): lifecycle-aware serverless capacity request for `poolsim plan lifecycle` and `POST /v1/plan/lifecycle`.
- [`schemas/proxy-capacity.schema.json`](schemas/proxy-capacity.schema.json): session-pinning proxy capacity request for `poolsim plan proxy` and `POST /v1/plan/proxy`.
- [`schemas/pool-metrics.schema.json`](schemas/pool-metrics.schema.json): framework telemetry adapter request for `POST /v1/telemetry/pool-metrics`.
- [`schemas/connection-ownership.schema.json`](schemas/connection-ownership.schema.json): connection ownership graph request for `poolsim graph ownership` and `POST /v1/graph/ownership`.
- [`schemas/leak-diagnosis.schema.json`](schemas/leak-diagnosis.schema.json): ordered pool telemetry for `poolsim diagnose leak` and `POST /v1/diagnose/leak`.

The schemas are forward-compatible by design: they require the fields Poolsim needs today, but allow additional properties so future optional fields do not immediately break older editor setups.

## Editor Usage

For Visual Studio Code, add a JSON schema association in `.vscode/settings.json`:

```json
{
  "json.schemas": [
    {
      "fileMatch": ["poolsim.json", "poolsim.*.json"],
      "url": "./docs/schemas/poolsim-config.schema.json"
    },
    {
      "fileMatch": ["poolsim-gate-policy.json"],
      "url": "./docs/schemas/gate-policy.schema.json"
    }
  ]
}
```

For repository-local configs, keep the schemas near the checked-in policy files and point the editor to the relative path.

## CI Validation

Use any JSON Schema validator that supports draft 2020-12. Example with `ajv-cli`:

```bash
npx ajv-cli validate \
  -s docs/schemas/poolsim-config.schema.json \
  -d docs/fixtures/cli-config.json
```

Telemetry config example:

```bash
npx ajv-cli validate \
  -s docs/schemas/telemetry.schema.json \
  -d docs/fixtures/telemetry.json
```

Endpoint classification example:

```bash
npx ajv-cli validate \
  -s docs/schemas/endpoint-classification.schema.json \
  -d docs/fixtures/endpoint-classification.json
```

Pooler compatibility example:

```bash
npx ajv-cli validate \
  -s docs/schemas/pooler-compatibility.schema.json \
  -d docs/fixtures/pooler-compatibility.json
```

Session-state compatibility example:

```bash
npx ajv-cli validate \
  -s docs/schemas/session-state-compatibility.schema.json \
  -d docs/fixtures/session-state-compatibility.json
```

Pooler evidence example:

```bash
npx ajv-cli validate \
  -s docs/schemas/pooler-evidence.schema.json \
  -d docs/fixtures/pooler-evidence.json
```

Serverless concurrency example:

```bash
npx ajv-cli validate \
  -s docs/schemas/serverless-concurrency.schema.json \
  -d docs/fixtures/serverless-concurrency.json
```

Connection ownership example:

```bash
npx ajv-cli validate \
  -s docs/schemas/connection-ownership.schema.json \
  -d docs/fixtures/connection-ownership.json
```

Leak diagnosis example:

```bash
npx ajv-cli validate \
  -s docs/schemas/leak-diagnosis.schema.json \
  -d docs/fixtures/leak-diagnosis.json
```

Gate policy files are commonly TOML in this repository. Convert TOML to JSON before validating against `gate-policy.schema.json`, or keep a JSON policy copy for CI validation.

## Compatibility Notes

The schemas describe the existing public config surface. They do not replace runtime validation in `poolsim-core`, and they intentionally do not change CLI behavior. If a config passes schema validation but violates a domain rule, Poolsim still returns the normal typed validation error at runtime.
