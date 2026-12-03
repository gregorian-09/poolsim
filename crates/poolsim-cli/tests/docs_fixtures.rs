use std::{
    path::PathBuf,
    process::{Command, Output},
};

#[cfg(unix)]
use std::os::unix::process::ExitStatusExt;

use serde_json::Value;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("workspace root should resolve")
}

fn bin_path() -> &'static str {
    env!("CARGO_BIN_EXE_poolsim-cli")
}

fn run_cli(args: &[&str]) -> std::process::Output {
    Command::new(bin_path())
        .args(args)
        .current_dir(workspace_root())
        .output()
        .expect("CLI process should start")
}

fn fixture(path: &str) -> String {
    workspace_root().join(path).display().to_string()
}

fn assert_success(output: &std::process::Output, context: &str) {
    assert!(
        output.status.success(),
        "{context} failed\nstatus: {:?}\nstdout:\n{}\nstderr:\n{}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
}

#[cfg(unix)]
#[test]
#[should_panic(expected = "intentional failure")]
fn assert_success_failure_message_is_covered() {
    let output = Output {
        status: std::process::ExitStatus::from_raw(1 << 8),
        stdout: b"stdout body".to_vec(),
        stderr: b"stderr body".to_vec(),
    };

    assert_success(&output, "intentional failure");
}

fn stdout_utf8(output: &std::process::Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("stdout should be valid UTF-8")
}

#[test]
fn docs_simulate_examples_work_for_json_table_and_samples_file_paths() {
    let json_output = run_cli(&[
        "--format",
        "json",
        "simulate",
        "--config",
        &fixture("docs/fixtures/cli-config.json"),
    ]);
    assert_success(&json_output, "JSON simulate docs example");
    let json: Value = serde_json::from_str(&stdout_utf8(&json_output))
        .expect("JSON simulate output should deserialize");
    assert!(json["optimal_pool_size"].is_number());
    assert!(json["sensitivity"].is_array());

    let table_output = run_cli(&[
        "--format",
        "table",
        "simulate",
        "--config",
        &fixture("docs/fixtures/cli-config.toml"),
    ]);
    assert_success(&table_output, "table simulate docs example");
    let table_stdout = stdout_utf8(&table_output);
    assert!(table_stdout.contains("optimal_pool_size"));
    assert!(table_stdout.contains("confidence_interval"));

    let samples_output = run_cli(&[
        "--format",
        "json",
        "simulate",
        "--config",
        &fixture("docs/fixtures/cli-config.json"),
        "--samples-file",
        &fixture("docs/fixtures/latencies.txt"),
    ]);
    assert_success(&samples_output, "samples-file simulate docs example");
    let samples_json: Value = serde_json::from_str(&stdout_utf8(&samples_output))
        .expect("samples-file simulate output should deserialize");
    assert!(samples_json["optimal_pool_size"].is_number());
}

#[test]
fn docs_evaluate_and_sweep_examples_work() {
    let evaluate_output = run_cli(&[
        "--format",
        "json",
        "evaluate",
        "--config",
        &fixture("docs/fixtures/cli-config.toml"),
        "--pool-size",
        "10",
    ]);
    assert_success(&evaluate_output, "evaluate docs example");
    let evaluation: Value = serde_json::from_str(&stdout_utf8(&evaluate_output))
        .expect("evaluate output should deserialize");
    assert_eq!(evaluation["pool_size"], 10);

    let sweep_output = run_cli(&[
        "--format",
        "csv",
        "sweep",
        "--config",
        &fixture("docs/fixtures/cli-config.json"),
    ]);
    let sweep_code = sweep_output
        .status
        .code()
        .expect("sweep example should exit with an integer status code");
    assert!(
        sweep_code == 0 || sweep_code == 2 || sweep_code == 3,
        "sweep docs example should produce a documented exit code\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&sweep_output.stdout),
        String::from_utf8_lossy(&sweep_output.stderr),
    );
    let csv = stdout_utf8(&sweep_output);
    assert!(csv
        .lines()
        .next()
        .expect("CSV should have header")
        .contains("pool_size"));
    assert!(csv.contains("p99_queue_wait_ms"));
}

#[test]
fn docs_batch_examples_work_for_json_and_toml_inputs() {
    let batch_json_output = run_cli(&[
        "--format",
        "json",
        "batch",
        "--config",
        &fixture("docs/fixtures/batch.json"),
    ]);
    assert_success(&batch_json_output, "batch JSON docs example");
    let batch_json: Value = serde_json::from_str(&stdout_utf8(&batch_json_output))
        .expect("batch JSON output should deserialize");
    assert_eq!(
        batch_json
            .as_array()
            .expect("batch output should be an array")
            .len(),
        2
    );

    let batch_toml_output = run_cli(&[
        "--format",
        "table",
        "batch",
        "--config",
        &fixture("docs/fixtures/batch.toml"),
    ]);
    assert_success(&batch_toml_output, "batch TOML docs example");
    let table = stdout_utf8(&batch_toml_output);
    assert!(table.contains("request_index"));
    assert!(table.contains("optimal_pool_size"));
}

#[test]
fn docs_compare_examples_work_for_json_csv_and_toml_inputs() {
    let json_output = run_cli(&[
        "--format",
        "json",
        "compare",
        "--config",
        &fixture("docs/fixtures/scenarios.json"),
    ]);
    assert_success(&json_output, "compare JSON docs example");
    let report: Value = serde_json::from_str(&stdout_utf8(&json_output))
        .expect("compare JSON output should deserialize");
    assert_eq!(report["baseline"], "normal");
    assert_eq!(
        report["rows"]
            .as_array()
            .expect("rows should be an array")
            .len(),
        3
    );
    assert!(report["rows"][1]["pool_size_delta"].is_number());

    let csv_output = run_cli(&[
        "--format",
        "csv",
        "compare",
        "--config",
        &fixture("docs/fixtures/scenarios.json"),
        "--baseline",
        "peak",
    ]);
    assert_success(&csv_output, "compare CSV docs example");
    let csv = stdout_utf8(&csv_output);
    assert!(csv.contains("scenario,baseline"));
    assert!(csv.contains("incident"));

    let toml_output = run_cli(&[
        "--format",
        "table",
        "compare",
        "--config",
        &fixture("docs/fixtures/scenarios.toml"),
    ]);
    assert_success(&toml_output, "compare TOML docs example");
    let table = stdout_utf8(&toml_output);
    assert!(table.contains("scenario_count"));
    assert!(table.contains("worst_saturation"));
}

#[test]
fn docs_budget_examples_work_for_json_csv_and_toml_inputs() {
    let json_output = run_cli(&[
        "--format",
        "json",
        "budget",
        "--config",
        &fixture("docs/fixtures/budget.json"),
    ]);
    assert_success(&json_output, "budget JSON docs example");
    let report: Value = serde_json::from_str(&stdout_utf8(&json_output))
        .expect("budget JSON output should deserialize");
    assert_eq!(report["status"], "Warning");
    assert!(
        report["services"]
            .as_array()
            .expect("services should be an array")
            .len()
            >= 3
    );

    let csv_output = run_cli(&[
        "--format",
        "csv",
        "budget",
        "--config",
        &fixture("docs/fixtures/budget.json"),
    ]);
    assert_success(&csv_output, "budget CSV docs example");
    let csv = stdout_utf8(&csv_output);
    assert!(csv.contains("allocated_total_connections"));
    assert!(csv.contains("checkout-api"));

    let toml_output = run_cli(&[
        "--format",
        "table",
        "budget",
        "--config",
        &fixture("docs/fixtures/budget.toml"),
    ]);
    assert_success(&toml_output, "budget TOML docs example");
    let table = stdout_utf8(&toml_output);
    assert!(table.contains("available_connections"));
    assert!(table.contains("billing-api"));
}

#[test]
fn docs_import_telemetry_example_works() {
    let json_output = run_cli(&[
        "--format",
        "json",
        "import",
        "telemetry",
        "--config",
        &fixture("docs/fixtures/telemetry.json"),
    ]);
    assert_success(&json_output, "telemetry import docs example");
    let recommendation: Value = serde_json::from_str(&stdout_utf8(&json_output))
        .expect("telemetry recommendation output should deserialize");
    assert_eq!(recommendation["service_name"], "checkout-api");
    assert!(recommendation["diff"]["current_pool_size"].is_number());
    assert!(recommendation["diff"]["recommended_pool_size"].is_number());

    let csv_output = run_cli(&[
        "--format",
        "csv",
        "import",
        "telemetry",
        "--config",
        &fixture("docs/fixtures/telemetry.json"),
        "--current-pool-size",
        "10",
    ]);
    assert_success(&csv_output, "telemetry import CSV docs example");
    let csv = stdout_utf8(&csv_output);
    assert!(csv.contains("recommended_pool_size"));
    assert!(csv.contains("pool_size_delta"));
}

#[test]
fn docs_import_prometheus_example_works() {
    let output = run_cli(&[
        "--format",
        "json",
        "import",
        "prometheus",
        "--response-file",
        &fixture("docs/fixtures/prometheus-responses.json"),
        "--service-name",
        "checkout-api",
        "--window",
        "5m",
        "--current-pool-size",
        "8",
        "--max-server-connections",
        "100",
        "--connection-overhead-ms",
        "2",
        "--min",
        "2",
        "--max",
        "20",
    ]);
    assert_success(&output, "prometheus import docs example");
    let recommendation: Value = serde_json::from_str(&stdout_utf8(&output))
        .expect("prometheus recommendation output should deserialize");
    assert_eq!(recommendation["service_name"], "checkout-api");
    assert_eq!(recommendation["window"], "5m");
    assert!(recommendation["diff"]["recommended_pool_size"].is_number());
}

#[test]
fn docs_import_otlp_example_works() {
    let output = run_cli(&[
        "--format",
        "json",
        "import",
        "otlp",
        "--config",
        &fixture("docs/fixtures/otlp-metrics.json"),
        "--service-name",
        "checkout-api",
        "--window",
        "5m",
        "--current-pool-size",
        "8",
        "--max-server-connections",
        "100",
        "--connection-overhead-ms",
        "2",
        "--min",
        "2",
        "--max",
        "20",
    ]);
    assert_success(&output, "OTLP import docs example");
    let recommendation: Value = serde_json::from_str(&stdout_utf8(&output))
        .expect("OTLP recommendation output should deserialize");
    assert_eq!(recommendation["service_name"], "checkout-api");
    assert_eq!(recommendation["window"], "5m");
    assert!(recommendation["diff"]["recommended_pool_size"].is_number());
}

#[test]
fn docs_gate_examples_work() {
    let telemetry_output = run_cli(&[
        "--format",
        "json",
        "gate",
        "--policy",
        &fixture("docs/fixtures/gate-policy.toml"),
        "telemetry",
        "--config",
        &fixture("docs/fixtures/telemetry.json"),
    ]);
    assert_success(&telemetry_output, "gate telemetry docs example");
    let report: Value = serde_json::from_str(&stdout_utf8(&telemetry_output))
        .expect("gate output should deserialize");
    assert_eq!(report["status"], "Pass");
    assert!(report["checks"].is_array());
    assert!(report["recommendation"]["diff"]["recommended_pool_size"].is_number());

    let prometheus_output = run_cli(&[
        "--format",
        "json",
        "gate",
        "--policy",
        &fixture("docs/fixtures/gate-policy.toml"),
        "prometheus",
        "--response-file",
        &fixture("docs/fixtures/prometheus-responses.json"),
        "--service-name",
        "checkout-api",
        "--window",
        "5m",
        "--current-pool-size",
        "8",
        "--max-server-connections",
        "100",
        "--connection-overhead-ms",
        "2",
        "--min",
        "2",
        "--max",
        "20",
    ]);
    assert_success(&prometheus_output, "gate prometheus docs example");
    let report: Value = serde_json::from_str(&stdout_utf8(&prometheus_output))
        .expect("gate prometheus output should deserialize");
    assert_eq!(report["service_name"], "checkout-api");
    assert_eq!(report["window"], "5m");

    let otlp_output = run_cli(&[
        "--format",
        "json",
        "gate",
        "--policy",
        &fixture("docs/fixtures/gate-policy.toml"),
        "otlp",
        "--config",
        &fixture("docs/fixtures/otlp-metrics.json"),
        "--service-name",
        "checkout-api",
        "--window",
        "5m",
        "--current-pool-size",
        "8",
        "--max-server-connections",
        "100",
        "--connection-overhead-ms",
        "2",
        "--min",
        "2",
        "--max",
        "20",
    ]);
    assert_success(&otlp_output, "gate OTLP docs example");
    let report: Value = serde_json::from_str(&stdout_utf8(&otlp_output))
        .expect("gate OTLP output should deserialize");
    assert_eq!(report["service_name"], "checkout-api");
    assert_eq!(report["window"], "5m");

    let failing_output = run_cli(&[
        "--format",
        "json",
        "gate",
        "--expected-pool-size",
        "999",
        "telemetry",
        "--config",
        &fixture("docs/fixtures/telemetry.json"),
    ]);
    assert_eq!(failing_output.status.code(), Some(2));
    let report: Value = serde_json::from_str(&stdout_utf8(&failing_output))
        .expect("failing gate output should deserialize");
    assert_eq!(report["status"], "Critical");
}

#[test]
fn docs_guard_examples_work() {
    let telemetry_output = run_cli(&[
        "--format",
        "json",
        "guard",
        "--policy",
        &fixture("docs/fixtures/gate-policy.toml"),
        "--max-current-rho",
        "0.95",
        "telemetry",
        "--config",
        &fixture("docs/fixtures/telemetry.json"),
    ]);
    assert_success(&telemetry_output, "guard telemetry docs example");
    let report: Value = serde_json::from_str(&stdout_utf8(&telemetry_output))
        .expect("guard output should deserialize");
    assert_eq!(report["status"], "Pass");
    assert_eq!(report["deployment_safe"], true);
    assert_eq!(report["exit_code"], 0);
    assert!(report["gate"]["checks"].is_array());

    let prometheus_output = run_cli(&[
        "--format",
        "json",
        "guard",
        "--max-current-p99-queue-wait-ms",
        "100",
        "--max-current-mean-queue-wait-ms",
        "20",
        "--max-current-rho",
        "0.95",
        "prometheus",
        "--response-file",
        &fixture("docs/fixtures/prometheus-responses.json"),
        "--service-name",
        "checkout-api",
        "--window",
        "5m",
        "--current-pool-size",
        "8",
        "--max-server-connections",
        "100",
        "--connection-overhead-ms",
        "2",
        "--min",
        "2",
        "--max",
        "20",
    ]);
    assert_success(&prometheus_output, "guard prometheus docs example");
    let report: Value = serde_json::from_str(&stdout_utf8(&prometheus_output))
        .expect("guard prometheus output should deserialize");
    assert_eq!(report["gate"]["service_name"], "checkout-api");
    assert_eq!(report["gate"]["window"], "5m");

    let otlp_output = run_cli(&[
        "--format",
        "json",
        "guard",
        "--max-current-p99-queue-wait-ms",
        "100",
        "--max-current-mean-queue-wait-ms",
        "20",
        "--max-current-rho",
        "0.95",
        "otlp",
        "--config",
        &fixture("docs/fixtures/otlp-metrics.json"),
        "--service-name",
        "checkout-api",
        "--window",
        "5m",
        "--current-pool-size",
        "8",
        "--max-server-connections",
        "100",
        "--connection-overhead-ms",
        "2",
        "--min",
        "2",
        "--max",
        "20",
    ]);
    assert_success(&otlp_output, "guard OTLP docs example");
    let report: Value = serde_json::from_str(&stdout_utf8(&otlp_output))
        .expect("guard OTLP output should deserialize");
    assert_eq!(report["gate"]["service_name"], "checkout-api");
    assert_eq!(report["gate"]["window"], "5m");

    let failing_output = run_cli(&[
        "--format",
        "json",
        "guard",
        "--max-current-rho",
        "0.01",
        "telemetry",
        "--config",
        &fixture("docs/fixtures/telemetry.json"),
    ]);
    assert_eq!(failing_output.status.code(), Some(2));
    let report: Value = serde_json::from_str(&stdout_utf8(&failing_output))
        .expect("failing guard output should deserialize");
    assert_eq!(report["status"], "Critical");
    assert_eq!(report["deployment_safe"], false);
}

#[test]
fn docs_doctor_examples_work() {
    let telemetry_output = run_cli(&[
        "--format",
        "json",
        "doctor",
        "telemetry",
        "--config",
        &fixture("docs/fixtures/telemetry.json"),
    ]);
    assert_success(&telemetry_output, "doctor telemetry docs example");
    let report: Value = serde_json::from_str(&stdout_utf8(&telemetry_output))
        .expect("doctor output should deserialize");
    assert!(report["status"].is_string());
    assert!(report["findings"].is_array());
    assert!(report["recommendation"]["diff"]["recommended_pool_size"].is_number());

    let prometheus_output = run_cli(&[
        "--format",
        "json",
        "doctor",
        "prometheus",
        "--response-file",
        &fixture("docs/fixtures/prometheus-responses.json"),
        "--service-name",
        "checkout-api",
        "--window",
        "5m",
        "--current-pool-size",
        "8",
        "--max-server-connections",
        "100",
        "--connection-overhead-ms",
        "2",
        "--min",
        "2",
        "--max",
        "20",
    ]);
    assert_success(&prometheus_output, "doctor prometheus docs example");
    let report: Value = serde_json::from_str(&stdout_utf8(&prometheus_output))
        .expect("doctor prometheus output should deserialize");
    assert_eq!(report["service_name"], "checkout-api");
    assert_eq!(report["window"], "5m");
    assert!(report["current_pool_size"].is_number());

    let otlp_output = run_cli(&[
        "--format",
        "json",
        "doctor",
        "otlp",
        "--config",
        &fixture("docs/fixtures/otlp-metrics.json"),
        "--service-name",
        "checkout-api",
        "--window",
        "5m",
        "--current-pool-size",
        "8",
        "--max-server-connections",
        "100",
        "--connection-overhead-ms",
        "2",
        "--min",
        "2",
        "--max",
        "20",
    ]);
    assert_success(&otlp_output, "doctor OTLP docs example");
    let report: Value = serde_json::from_str(&stdout_utf8(&otlp_output))
        .expect("doctor OTLP output should deserialize");
    assert_eq!(report["service_name"], "checkout-api");
    assert_eq!(report["window"], "5m");

    let pgbouncer_output = run_cli(&[
        "--format",
        "json",
        "doctor",
        "pgbouncer-pools",
        "--file",
        &fixture("docs/fixtures/pgbouncer-show-pools.csv"),
        "--label",
        "checkout-production",
        "--pooler-backend-limit",
        "15",
        "--application-active",
        "4",
        "--application-max",
        "16",
        "--application-waiting",
        "0",
    ]);
    assert_eq!(
        pgbouncer_output.status.code(),
        Some(2),
        "saturated downstream pooler docs example should return exit 2"
    );
    let report: Value = serde_json::from_str(&stdout_utf8(&pgbouncer_output))
        .expect("doctor PgBouncer output should deserialize");
    assert_eq!(report["status"], "downstream-pooler-saturated");
    assert_eq!(report["application_utilization"], 0.25);
    assert_eq!(report["pooler"]["observed_backend_connections"], 15);
}

#[test]
fn docs_generate_config_examples_work() {
    let telemetry_output = run_cli(&[
        "--format",
        "json",
        "generate-config",
        "--framework",
        "sqlx",
        "--pool-name",
        "checkout-pool",
        "telemetry",
        "--config",
        &fixture("docs/fixtures/telemetry.json"),
    ]);
    assert_success(&telemetry_output, "generate-config telemetry docs example");
    let telemetry_report: Value = serde_json::from_str(&stdout_utf8(&telemetry_output))
        .expect("generate-config telemetry output should deserialize");
    assert_eq!(telemetry_report["framework"], "sqlx");
    assert_eq!(telemetry_report["source"], "telemetry");
    assert!(telemetry_report["recommended_pool_size"].is_number());
    assert!(telemetry_report["snippet"]
        .as_str()
        .unwrap_or_default()
        .contains(".max_connections("));

    let prometheus_output = run_cli(&[
        "--format",
        "json",
        "generate-config",
        "--framework",
        "spring-boot",
        "prometheus",
        "--response-file",
        &fixture("docs/fixtures/prometheus-responses.json"),
        "--service-name",
        "checkout-api",
        "--window",
        "5m",
        "--current-pool-size",
        "8",
        "--max-server-connections",
        "100",
        "--connection-overhead-ms",
        "2",
        "--min",
        "2",
        "--max",
        "20",
    ]);
    assert_success(
        &prometheus_output,
        "generate-config prometheus docs example",
    );
    let prometheus_report: Value = serde_json::from_str(&stdout_utf8(&prometheus_output))
        .expect("generate-config prometheus output should deserialize");
    assert_eq!(prometheus_report["framework"], "spring-boot");
    assert_eq!(prometheus_report["source"], "prometheus");
    assert!(prometheus_report["snippet"]
        .as_str()
        .unwrap_or_default()
        .contains("maximum-pool-size"));

    let otlp_output = run_cli(&[
        "--format",
        "json",
        "generate-config",
        "--framework",
        "sqlx",
        "--pool-name",
        "checkout-pool",
        "otlp",
        "--config",
        &fixture("docs/fixtures/otlp-metrics.json"),
        "--service-name",
        "checkout-api",
        "--window",
        "5m",
        "--current-pool-size",
        "8",
        "--max-server-connections",
        "100",
        "--connection-overhead-ms",
        "2",
        "--min",
        "2",
        "--max",
        "20",
    ]);
    assert_success(&otlp_output, "generate-config OTLP docs example");
    let otlp_report: Value = serde_json::from_str(&stdout_utf8(&otlp_output))
        .expect("generate-config OTLP output should deserialize");
    assert_eq!(otlp_report["framework"], "sqlx");
    assert_eq!(otlp_report["source"], "otlp");
    assert!(otlp_report["snippet"]
        .as_str()
        .unwrap_or_default()
        .contains(".max_connections("));

    let simulate_output = run_cli(&[
        "--format",
        "csv",
        "generate-config",
        "--framework",
        "node-pg",
        "simulate",
        "--config",
        &fixture("docs/fixtures/cli-config.json"),
    ]);
    assert_success(&simulate_output, "generate-config simulate docs example");
    let csv = stdout_utf8(&simulate_output);
    assert!(csv.contains("framework,node-pg"));
    assert!(csv.contains("new Pool"));
}

#[test]
fn docs_warn_exit_example_is_stable() {
    let output = run_cli(&[
        "--warn-exit",
        "evaluate",
        "--config",
        &fixture("docs/fixtures/cli-config.json"),
        "--pool-size",
        "1",
    ]);
    let code = output
        .status
        .code()
        .expect("CLI should exit with an integer status code");
    assert!(
        code == 2 || code == 3,
        "warn-exit example should produce a non-zero advisory or critical exit\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
}

#[test]
fn docs_json_schemas_are_valid_json_and_match_fixture_shapes() {
    let schema_paths = [
        "docs/schemas/poolsim-config.schema.json",
        "docs/schemas/batch.schema.json",
        "docs/schemas/scenarios.schema.json",
        "docs/schemas/budget.schema.json",
        "docs/schemas/telemetry.schema.json",
        "docs/schemas/gate-policy.schema.json",
        "docs/schemas/endpoint-classification.schema.json",
        "docs/schemas/pooler-compatibility.schema.json",
        "docs/schemas/pooler-evidence.schema.json",
        "docs/schemas/session-state-compatibility.schema.json",
        "docs/schemas/serverless-concurrency.schema.json",
        "docs/schemas/serverless-lifecycle.schema.json",
        "docs/schemas/proxy-capacity.schema.json",
        "docs/schemas/pool-metrics.schema.json",
        "docs/schemas/connection-ownership.schema.json",
    ];

    for path in schema_paths {
        let schema_text = std::fs::read_to_string(workspace_root().join(path))
            .unwrap_or_else(|err| panic!("{path} should be readable: {err}"));
        let schema: Value = serde_json::from_str(&schema_text)
            .unwrap_or_else(|err| panic!("{path} should be valid JSON: {err}"));
        assert_eq!(
            schema["$schema"],
            "https://json-schema.org/draft/2020-12/schema"
        );
        assert!(schema["title"].is_string(), "{path} should have a title");
    }

    let simulation: Value = serde_json::from_str(
        &std::fs::read_to_string(workspace_root().join("docs/fixtures/cli-config.json"))
            .expect("simulation fixture should be readable"),
    )
    .expect("simulation fixture should parse");
    assert!(simulation["workload"].is_object());
    assert!(simulation["pool"].is_object());

    let batch: Value = serde_json::from_str(
        &std::fs::read_to_string(workspace_root().join("docs/fixtures/batch.json"))
            .expect("batch fixture should be readable"),
    )
    .expect("batch fixture should parse");
    assert!(batch.as_array().is_some_and(|items| !items.is_empty()));

    let scenarios: Value = serde_json::from_str(
        &std::fs::read_to_string(workspace_root().join("docs/fixtures/scenarios.json"))
            .expect("scenario fixture should be readable"),
    )
    .expect("scenario fixture should parse");
    assert!(scenarios["scenarios"]
        .as_array()
        .is_some_and(|items| !items.is_empty()));

    let budget: Value = serde_json::from_str(
        &std::fs::read_to_string(workspace_root().join("docs/fixtures/budget.json"))
            .expect("budget fixture should be readable"),
    )
    .expect("budget fixture should parse");
    assert!(budget["services"]
        .as_array()
        .is_some_and(|items| !items.is_empty()));

    let telemetry: Value = serde_json::from_str(
        &std::fs::read_to_string(workspace_root().join("docs/fixtures/telemetry.json"))
            .expect("telemetry fixture should be readable"),
    )
    .expect("telemetry fixture should parse");
    assert!(telemetry["telemetry"].is_object());

    let gate_policy_text =
        std::fs::read_to_string(workspace_root().join("docs/fixtures/gate-policy.toml"))
            .expect("gate policy fixture should be readable");
    let gate_policy: toml::Value = gate_policy_text
        .parse()
        .expect("gate policy fixture should parse as TOML");
    assert!(gate_policy.get("max_saturation").is_some());

    let endpoint: Value = serde_json::from_str(
        &std::fs::read_to_string(
            workspace_root().join("docs/fixtures/endpoint-classification.json"),
        )
        .expect("endpoint classification fixture should be readable"),
    )
    .expect("endpoint classification fixture should parse");
    assert!(endpoint["endpoint"].is_string());

    let pooler: Value = serde_json::from_str(
        &std::fs::read_to_string(workspace_root().join("docs/fixtures/pooler-compatibility.json"))
            .expect("pooler compatibility fixture should be readable"),
    )
    .expect("pooler compatibility fixture should parse");
    assert!(pooler["pooler"].is_string());
    assert!(pooler["features_used"]
        .as_array()
        .is_some_and(|items| !items.is_empty()));

    let pooler_evidence: Value = serde_json::from_str(
        &std::fs::read_to_string(workspace_root().join("docs/fixtures/pooler-evidence.json"))
            .expect("pooler evidence fixture should be readable"),
    )
    .expect("pooler evidence fixture should parse");
    assert_eq!(pooler_evidence["pooler"], "pg-bouncer");
    assert!(pooler_evidence["server_active"].is_number());

    let session_state: Value = serde_json::from_str(
        &std::fs::read_to_string(
            workspace_root().join("docs/fixtures/session-state-compatibility.json"),
        )
        .expect("session-state compatibility fixture should be readable"),
    )
    .expect("session-state compatibility fixture should parse");
    assert_eq!(session_state["client"], "sqlx");
    assert!(session_state["pooler_config"].is_object());

    let serverless: Value = serde_json::from_str(
        &std::fs::read_to_string(
            workspace_root().join("docs/fixtures/serverless-concurrency.json"),
        )
        .expect("serverless concurrency fixture should be readable"),
    )
    .expect("serverless concurrency fixture should parse");
    assert!(serverless["platform"].is_string());
    assert!(serverless["app_pool_size_per_environment"].is_number());

    let ownership: Value = serde_json::from_str(
        &std::fs::read_to_string(workspace_root().join("docs/fixtures/connection-ownership.json"))
            .expect("connection ownership fixture should be readable"),
    )
    .expect("connection ownership fixture should parse");
    assert!(ownership["runtime_units"].is_number());
    assert!(ownership["app_pool_size_per_runtime_unit"].is_number());
}

#[test]
fn docs_endpoint_and_pooler_examples_work() {
    let endpoint_output = run_cli(&[
        "--format",
        "json",
        "classify",
        "endpoint",
        "--endpoint",
        "postgres://user:secret@aws-0-us.pooler.supabase.com:6543/postgres?password=secret",
        "--workflow",
        "migration",
    ]);
    assert_eq!(
        endpoint_output.status.code(),
        Some(2),
        "endpoint workflow mismatch should exit 2\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&endpoint_output.stdout),
        String::from_utf8_lossy(&endpoint_output.stderr)
    );
    let endpoint: Value = serde_json::from_str(&stdout_utf8(&endpoint_output))
        .expect("endpoint classification output should parse");
    assert_eq!(endpoint["endpoint_kind"], "transaction-pooler");
    assert_eq!(endpoint["workflow_compatible"], false);
    assert!(endpoint["redacted_endpoint"]
        .as_str()
        .expect("redacted endpoint")
        .contains("<redacted>"));

    let pooler_output = run_cli(&[
        "--format",
        "json",
        "check",
        "pooler",
        "--pooler",
        "pg-bouncer",
        "--mode",
        "transaction",
        "--uses",
        "temporary-tables",
        "--uses",
        "advisory-locks",
    ]);
    assert_eq!(
        pooler_output.status.code(),
        Some(2),
        "pooler incompatibility should exit 2\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&pooler_output.stdout),
        String::from_utf8_lossy(&pooler_output.stderr)
    );
    let pooler: Value =
        serde_json::from_str(&stdout_utf8(&pooler_output)).expect("pooler output should parse");
    assert_eq!(pooler["compatible"], "incompatible");
    assert_eq!(
        pooler["incompatible_features"]
            .as_array()
            .expect("features array")
            .len(),
        2
    );

    let prepared_output = run_cli(&[
        "--format",
        "json",
        "check",
        "pooler",
        "--pooler",
        "pg-bouncer",
        "--mode",
        "transaction",
        "--uses",
        "prepared-statements",
        "--max-prepared-statements",
        "100",
    ]);
    assert_success(&prepared_output, "prepared statement pooler evidence");
    let prepared: Value =
        serde_json::from_str(&stdout_utf8(&prepared_output)).expect("prepared output should parse");
    assert_eq!(prepared["compatible"], "compatible");

    let session_state_output = run_cli(&[
        "--format",
        "json",
        "check",
        "session-state",
        "--client",
        "sqlx",
        "--pooler",
        "pg-bouncer",
        "--mode",
        "transaction",
        "--uses",
        "prepared-statements",
        "--max-prepared-statements",
        "100",
    ]);
    assert_success(
        &session_state_output,
        "session-state compatibility evidence",
    );
    let session_state: Value = serde_json::from_str(&stdout_utf8(&session_state_output))
        .expect("session-state output should parse");
    assert_eq!(session_state["client"], "sqlx");
    assert_eq!(session_state["pooler_report"]["compatible"], "compatible");
    assert!(session_state["client_guidance"]
        .as_array()
        .is_some_and(|items| !items.is_empty()));

    let supavisor_output = run_cli(&[
        "--format",
        "json",
        "check",
        "session-state",
        "--client",
        "prisma",
        "--pooler",
        "supavisor",
        "--mode",
        "transaction",
    ]);
    assert_eq!(supavisor_output.status.code(), Some(2));
    let supavisor: Value = serde_json::from_str(&stdout_utf8(&supavisor_output))
        .expect("supavisor session-state output should parse");
    assert_eq!(supavisor["compatible"], "incompatible");
}

#[test]
fn docs_pooler_evidence_examples_work() {
    let output = run_cli(&[
        "--format",
        "json",
        "import",
        "pooler-evidence",
        "--config",
        &fixture("docs/fixtures/pooler-evidence.json"),
    ]);
    assert_success(&output, "pooler evidence import");
    let report: Value =
        serde_json::from_str(&stdout_utf8(&output)).expect("pooler evidence output should parse");
    assert_eq!(report["status"], "healthy");
    assert_eq!(report["observed_client_connections"], 42);
    assert_eq!(report["observed_backend_connections"], 15);
    assert_eq!(report["backend_utilization"], 0.5);

    let unique = format!(
        "{}_{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock should be after epoch")
            .as_nanos()
    );
    let waiting_path = std::env::temp_dir().join(format!("pooler-evidence-waiting-{unique}.json"));
    std::fs::write(
        &waiting_path,
        r#"{
          "pooler": "pg-bouncer",
          "mode": "transaction",
          "client_active": 100,
          "client_waiting": 3,
          "server_active": 8,
          "server_idle": 2,
          "pooler_backend_limit": 20
        }"#,
    )
    .expect("waiting pooler evidence fixture should be written");
    let waiting_output = run_cli(&[
        "--warn-exit",
        "--format",
        "json",
        "import",
        "pooler-evidence",
        "--config",
        waiting_path.to_str().expect("temp path should be UTF-8"),
    ]);
    assert_eq!(waiting_output.status.code(), Some(3));
    let waiting: Value = serde_json::from_str(&stdout_utf8(&waiting_output))
        .expect("waiting pooler evidence output should parse");
    assert_eq!(waiting["status"], "client-waiting");
}

#[test]
fn docs_pgbouncer_show_pools_examples_work() {
    let output = run_cli(&[
        "--format",
        "json",
        "import",
        "pgbouncer-pools",
        "--file",
        &fixture("docs/fixtures/pgbouncer-show-pools.csv"),
        "--label",
        "checkout-pgbouncer",
        "--pooler-client-limit",
        "500",
        "--pooler-backend-limit",
        "30",
    ]);
    assert_success(&output, "PgBouncer SHOW POOLS import");
    let report: Value = serde_json::from_str(&stdout_utf8(&output))
        .expect("PgBouncer SHOW POOLS output should parse");
    assert_eq!(report["status"], "healthy");
    assert_eq!(report["pooler"], "pg-bouncer");
    assert_eq!(report["mode"], "transaction");
    assert_eq!(report["label"], "checkout-pgbouncer");
    assert_eq!(report["observed_client_connections"], 42);
    assert_eq!(report["observed_backend_connections"], 15);
    assert_eq!(report["backend_utilization"], 0.5);
}

#[test]
fn docs_serverless_plan_examples_work() {
    let safe_output = run_cli(&[
        "--format",
        "json",
        "plan",
        "serverless",
        "--platform",
        "aws-lambda",
        "--max-concurrent-invocations",
        "120",
        "--reserved-concurrency",
        "80",
        "--pool-size",
        "2",
        "--database-backend-limit",
        "240",
        "--warm-reuse-ratio",
        "0.72",
    ]);
    assert_success(&safe_output, "serverless plan safe example");
    let safe: Value =
        serde_json::from_str(&stdout_utf8(&safe_output)).expect("serverless output should parse");
    assert_eq!(safe["status"], "pass");
    assert_eq!(safe["effective_concurrency"], 80);
    assert_eq!(safe["worst_case_app_pool_connections"], 160);

    let critical_output = run_cli(&[
        "--format",
        "json",
        "plan",
        "serverless",
        "--platform",
        "vercel-functions",
        "--max-concurrent-invocations",
        "200",
        "--pool-size-per-environment",
        "4",
        "--database-backend-limit",
        "300",
    ]);
    assert_eq!(critical_output.status.code(), Some(2));
    let critical: Value = serde_json::from_str(&stdout_utf8(&critical_output))
        .expect("critical serverless output should parse");
    assert_eq!(critical["status"], "critical");
    assert_eq!(critical["direct_database_backend_upper_bound"], 800);

    let external_output = run_cli(&[
        "--format",
        "json",
        "plan",
        "serverless",
        "--platform",
        "cloudflare-workers",
        "--max-concurrent-invocations",
        "500",
        "--pool-size",
        "1",
        "--external-pooler",
        "cloudflare-hyperdrive",
        "--database-backend-limit",
        "100",
        "--warm-reuse-ratio",
        "0.20",
    ]);
    assert_success(&external_output, "serverless external pooler example");
    let external: Value = serde_json::from_str(&stdout_utf8(&external_output))
        .expect("external pooler output should parse");
    assert_eq!(external["status"], "warning");
    assert_eq!(external["direct_database_backend_upper_bound"], Value::Null);
    assert_eq!(external["uses_external_pooler"], true);
}

#[test]
fn docs_serverless_lifecycle_plan_example_works() {
    let output = run_cli(&[
        "--format",
        "json",
        "plan",
        "lifecycle",
        "--config",
        &fixture("docs/fixtures/serverless-lifecycle.json"),
    ]);
    assert_success(&output, "serverless lifecycle plan docs example");
    let report: Value = serde_json::from_str(&stdout_utf8(&output))
        .expect("serverless lifecycle output should parse");
    assert_eq!(report["status"], "warning");
    assert_eq!(report["lifecycle_peak_connections"], 440);
    assert_eq!(report["cold_start_prefill_connections_per_minute"], 60);
}

#[test]
fn docs_proxy_capacity_plan_example_works() {
    let output = run_cli(&[
        "--format",
        "json",
        "plan",
        "proxy",
        "--config",
        &fixture("docs/fixtures/proxy-capacity.json"),
    ]);
    assert_success(&output, "proxy capacity plan docs example");
    let report: Value =
        serde_json::from_str(&stdout_utf8(&output)).expect("proxy capacity output should parse");
    assert_eq!(report["status"], "warning");
    assert_eq!(report["pinned_backend_connections"], 20);
    assert_eq!(report["shareable_backend_connections"], 20);
    assert_eq!(report["total_backend_demand"], 32.0);
    assert!(
        report["p99_borrow_wait_ms"]
            .as_f64()
            .expect("p99 wait should be a JSON number")
            >= 0.0
    );
}

#[test]
fn docs_prisma_pool_metrics_adapter_example_works() {
    let output = run_cli(&[
        "--format",
        "json",
        "import",
        "pool-metrics",
        "--source",
        "prisma-metrics-v6",
        "--config",
        &fixture("docs/fixtures/prisma-pool-metrics-v6.json"),
        "--max-connections",
        "20",
    ]);
    assert_success(&output, "Prisma pool metrics adapter docs example");
    let snapshot: Value =
        serde_json::from_str(&stdout_utf8(&output)).expect("pool metrics output should parse");
    assert_eq!(snapshot["active_connections"], 4);
    assert_eq!(snapshot["idle_connections"], 8);
    assert_eq!(snapshot["waiting_requests"], 1);
    assert_eq!(snapshot["max_connections"], 20);
    assert_eq!(snapshot["confidence"], "high");
}

#[test]
fn docs_connection_ownership_examples_work() {
    let complete_output = run_cli(&[
        "--format",
        "json",
        "graph",
        "ownership",
        "--service-name",
        "checkout-api",
        "--runtime-units",
        "12",
        "--pool-size",
        "10",
        "--endpoint-kind",
        "database-proxy",
        "--external-pooler",
        "rds-proxy",
        "--pooler-client-limit",
        "1000",
        "--pooler-backend-limit",
        "90",
        "--database-backend-limit",
        "120",
        "--session-pinning-risk",
        "medium",
    ]);
    assert_success(&complete_output, "connection ownership complete example");
    let complete: Value = serde_json::from_str(&stdout_utf8(&complete_output))
        .expect("connection ownership output should parse");
    assert_eq!(complete["status"], "complete");
    assert_eq!(complete["app_connection_upper_bound"], 120);
    assert_eq!(complete["database_backend_upper_bound"], 90);
    assert!(complete["nodes"]
        .as_array()
        .is_some_and(|nodes| { nodes.iter().any(|node| node["id"] == "pooler-backend") }));

    let unsafe_output = run_cli(&[
        "--format",
        "json",
        "graph",
        "ownership",
        "--runtime-units",
        "12",
        "--pool-size",
        "10",
        "--database-backend-limit",
        "100",
    ]);
    assert_eq!(unsafe_output.status.code(), Some(2));
    let unsafe_report: Value = serde_json::from_str(&stdout_utf8(&unsafe_output))
        .expect("unsafe ownership output should parse");
    assert_eq!(unsafe_report["status"], "unsafe");
    assert_eq!(unsafe_report["database_backend_upper_bound"], 120);
}

#[test]
fn docs_html_output_examples_work_for_major_commands() {
    let commands: Vec<Vec<String>> = vec![
        vec![
            "simulate".to_string(),
            "--config".to_string(),
            fixture("docs/fixtures/cli-config.json"),
        ],
        vec![
            "evaluate".to_string(),
            "--config".to_string(),
            fixture("docs/fixtures/cli-config.json"),
            "--pool-size".to_string(),
            "10".to_string(),
        ],
        vec![
            "sweep".to_string(),
            "--config".to_string(),
            fixture("docs/fixtures/cli-config.json"),
        ],
        vec![
            "batch".to_string(),
            "--config".to_string(),
            fixture("docs/fixtures/batch.json"),
        ],
        vec![
            "compare".to_string(),
            "--config".to_string(),
            fixture("docs/fixtures/scenarios.json"),
        ],
        vec![
            "budget".to_string(),
            "--config".to_string(),
            fixture("docs/fixtures/budget.json"),
        ],
        vec![
            "plan".to_string(),
            "serverless".to_string(),
            "--platform".to_string(),
            "aws-lambda".to_string(),
            "--max-concurrent-invocations".to_string(),
            "120".to_string(),
            "--reserved-concurrency".to_string(),
            "80".to_string(),
            "--pool-size".to_string(),
            "2".to_string(),
            "--database-backend-limit".to_string(),
            "200".to_string(),
        ],
        vec![
            "graph".to_string(),
            "ownership".to_string(),
            "--runtime-units".to_string(),
            "12".to_string(),
            "--pool-size".to_string(),
            "10".to_string(),
            "--endpoint-kind".to_string(),
            "database-proxy".to_string(),
            "--external-pooler".to_string(),
            "rds-proxy".to_string(),
            "--pooler-backend-limit".to_string(),
            "90".to_string(),
            "--database-backend-limit".to_string(),
            "120".to_string(),
        ],
        vec![
            "check".to_string(),
            "session-state".to_string(),
            "--client".to_string(),
            "sqlx".to_string(),
            "--pooler".to_string(),
            "pg-bouncer".to_string(),
            "--mode".to_string(),
            "transaction".to_string(),
            "--uses".to_string(),
            "prepared-statements".to_string(),
            "--max-prepared-statements".to_string(),
            "100".to_string(),
        ],
        vec![
            "import".to_string(),
            "telemetry".to_string(),
            "--config".to_string(),
            fixture("docs/fixtures/telemetry.json"),
        ],
        vec![
            "import".to_string(),
            "pooler-evidence".to_string(),
            "--config".to_string(),
            fixture("docs/fixtures/pooler-evidence.json"),
        ],
        vec![
            "import".to_string(),
            "pgbouncer-pools".to_string(),
            "--file".to_string(),
            fixture("docs/fixtures/pgbouncer-show-pools.csv"),
            "--pooler-backend-limit".to_string(),
            "30".to_string(),
        ],
        vec![
            "gate".to_string(),
            "--policy".to_string(),
            fixture("docs/fixtures/gate-policy.toml"),
            "telemetry".to_string(),
            "--config".to_string(),
            fixture("docs/fixtures/telemetry.json"),
        ],
        vec![
            "guard".to_string(),
            "--policy".to_string(),
            fixture("docs/fixtures/gate-policy.toml"),
            "telemetry".to_string(),
            "--config".to_string(),
            fixture("docs/fixtures/telemetry.json"),
        ],
        vec![
            "doctor".to_string(),
            "telemetry".to_string(),
            "--config".to_string(),
            fixture("docs/fixtures/telemetry.json"),
        ],
        vec![
            "generate-config".to_string(),
            "--framework".to_string(),
            "sqlx".to_string(),
            "telemetry".to_string(),
            "--config".to_string(),
            fixture("docs/fixtures/telemetry.json"),
        ],
        vec![
            "import".to_string(),
            "otlp".to_string(),
            "--config".to_string(),
            fixture("docs/fixtures/otlp-metrics.json"),
            "--current-pool-size".to_string(),
            "8".to_string(),
            "--max-server-connections".to_string(),
            "100".to_string(),
            "--min".to_string(),
            "2".to_string(),
            "--max".to_string(),
            "20".to_string(),
        ],
    ];

    for command in commands {
        let mut args = vec!["--format".to_string(), "html".to_string()];
        args.extend(command);
        let borrowed: Vec<&str> = args.iter().map(String::as_str).collect();
        let output = run_cli(&borrowed);
        let code = output
            .status
            .code()
            .expect("HTML command should exit with an integer status code");
        assert!(
            code == 0 || code == 2 || code == 3,
            "HTML command produced an unexpected exit code {code}\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr),
        );
        let html = stdout_utf8(&output);
        assert!(html.starts_with("<!doctype html>"));
        assert!(html.contains("Poolsim report"));
        assert!(html.contains("Raw JSON"));
    }
}

#[test]
fn docs_init_example_generates_runnable_config_and_policy() {
    let unique = format!(
        "{}_{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock should be after epoch")
            .as_nanos()
    );
    let config_path = std::env::temp_dir().join(format!("poolsim_init_docs_{unique}.json"));
    let policy_path = std::env::temp_dir().join(format!("poolsim_init_docs_{unique}.toml"));

    let output = run_cli(&[
        "--format",
        "json",
        "init",
        "--framework",
        "sqlx",
        "--database",
        "postgres",
        "--expected-rps",
        "180",
        "--p50",
        "8",
        "--p95",
        "30",
        "--p99",
        "70",
        "--max-server-connections",
        "100",
        "--connection-overhead-ms",
        "2",
        "--min",
        "2",
        "--max",
        "20",
        "--output",
        config_path.to_str().expect("config path should be UTF-8"),
        "--policy-output",
        policy_path.to_str().expect("policy path should be UTF-8"),
    ]);
    assert_success(&output, "init docs example");
    let report: Value =
        serde_json::from_str(&stdout_utf8(&output)).expect("init JSON output should deserialize");
    assert_eq!(report["framework"], "sqlx");
    assert_eq!(report["database"], "postgres");

    let generated_config: Value = serde_json::from_str(
        &std::fs::read_to_string(&config_path).expect("generated config should be readable"),
    )
    .expect("generated config should parse as JSON");
    assert_eq!(generated_config["workload"]["requests_per_second"], 180.0);

    let generated_policy: toml::Value = std::fs::read_to_string(&policy_path)
        .expect("generated policy should be readable")
        .parse()
        .expect("generated policy should parse as TOML");
    assert_eq!(generated_policy["max_saturation"].as_str(), Some("Warning"));

    let simulate_output = run_cli(&[
        "--format",
        "json",
        "simulate",
        "--config",
        config_path.to_str().expect("config path should be UTF-8"),
    ]);
    assert_success(&simulate_output, "generated init config simulate example");

    let overwrite_output = run_cli(&[
        "init",
        "--output",
        config_path.to_str().expect("config path should be UTF-8"),
        "--policy-output",
        policy_path.to_str().expect("policy path should be UTF-8"),
    ]);
    assert_eq!(overwrite_output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&overwrite_output.stderr).contains("refusing to overwrite"));

    let _ = std::fs::remove_file(config_path);
    let _ = std::fs::remove_file(policy_path);
}

#[test]
fn docs_explain_examples_keep_machine_stdout_parseable() {
    let simulate_output = run_cli(&[
        "--format",
        "json",
        "simulate",
        "--config",
        &fixture("docs/fixtures/cli-config.json"),
        "--explain",
    ]);
    assert_success(&simulate_output, "simulate explain docs example");
    let json: Value = serde_json::from_str(&stdout_utf8(&simulate_output))
        .expect("simulate --explain JSON stdout should remain parseable");
    assert!(json["optimal_pool_size"].is_number());
    let stderr = String::from_utf8_lossy(&simulate_output.stderr);
    assert!(stderr.contains("Poolsim recommends a pool"));
    assert!(stderr.contains("rho"));

    let evaluate_output = run_cli(&[
        "--format",
        "json",
        "evaluate",
        "--config",
        &fixture("docs/fixtures/cli-config.json"),
        "--pool-size",
        "10",
        "--explain",
    ]);
    assert_success(&evaluate_output, "evaluate explain docs example");
    let json: Value = serde_json::from_str(&stdout_utf8(&evaluate_output))
        .expect("evaluate --explain JSON stdout should remain parseable");
    assert_eq!(json["pool_size"], 10);
    assert!(String::from_utf8_lossy(&evaluate_output.stderr).contains("pool of 10"));

    let sweep_output = run_cli(&[
        "--format",
        "json",
        "sweep",
        "--config",
        &fixture("docs/fixtures/cli-config.json"),
        "--explain",
    ]);
    let code = sweep_output
        .status
        .code()
        .expect("sweep should exit with an integer code");
    assert!(code == 0 || code == 2 || code == 3);
    let json: Value = serde_json::from_str(&stdout_utf8(&sweep_output))
        .expect("sweep --explain JSON stdout should remain parseable");
    assert!(json.as_array().is_some_and(|rows| !rows.is_empty()));
    assert!(String::from_utf8_lossy(&sweep_output.stderr).contains("sensitivity sweep"));
}

#[test]
fn docs_ci_integration_assets_are_wired_to_existing_commands() {
    let action = std::fs::read_to_string(workspace_root().join("action.yml"))
        .expect("GitHub action metadata should be readable");
    assert!(action.contains("runs:"));
    assert!(action.contains("using: composite"));
    assert!(action.contains("cargo install poolsim-cli"));
    assert!(action.contains("poolsim --format json gate"));
    assert!(action.contains("telemetry"));
    assert!(action.contains("prometheus"));

    let gitlab = std::fs::read_to_string(
        workspace_root().join("templates/gitlab/poolsim-capacity-gate.gitlab-ci.yml"),
    )
    .expect("GitLab capacity gate template should be readable");
    assert!(gitlab.contains("poolsim_capacity_gate"));
    assert!(gitlab.contains("poolsim --format json gate"));
    assert!(gitlab.contains("$POOLSIM_POLICY"));

    let docker = std::fs::read_to_string(workspace_root().join(".github/workflows/docker.yml"))
        .expect("Docker workflow should be readable");
    assert!(docker.contains("workflow_dispatch"));
    assert!(docker.contains("tags:"));
    assert!(docker.contains("actions/checkout@v6"));
    assert!(docker.contains("docker/build-push-action@v6"));
    assert!(!docker.contains("branches:"));
}

#[test]
fn docs_connection_profile_examples_work_and_keep_explicit_overhead_precedence() {
    let profile_output = run_cli(&[
        "--format",
        "json",
        "simulate",
        "--rps",
        "180",
        "--p50",
        "8",
        "--p95",
        "30",
        "--p99",
        "70",
        "--max-server-connections",
        "100",
        "--connection-profile",
        "rds-proxy",
        "--min",
        "2",
        "--max",
        "20",
    ]);
    assert_success(&profile_output, "connection profile docs example");
    let profile_json: Value =
        serde_json::from_str(&stdout_utf8(&profile_output)).expect("profile output should be JSON");
    assert!(profile_json["optimal_pool_size"].is_number());

    let explicit_output = run_cli(&[
        "--format",
        "json",
        "simulate",
        "--rps",
        "180",
        "--p50",
        "8",
        "--p95",
        "30",
        "--p99",
        "70",
        "--max-server-connections",
        "100",
        "--connection-profile",
        "rds-proxy",
        "--connection-overhead-ms",
        "3",
        "--min",
        "2",
        "--max",
        "20",
    ]);
    assert_success(
        &explicit_output,
        "explicit overhead precedence docs example",
    );
    let explicit_json: Value = serde_json::from_str(&stdout_utf8(&explicit_output))
        .expect("explicit output should be JSON");
    assert!(explicit_json["optimal_pool_size"].is_number());
}

#[test]
fn docs_pgbouncer_time_series_example_reports_queue_growth() {
    let output = run_cli(&[
        "--format",
        "json",
        "--warn-exit",
        "import",
        "pgbouncer-timeseries",
        "--previous",
        &fixture("docs/fixtures/pgbouncer-timeseries-previous.json"),
        "--current",
        &fixture("docs/fixtures/pgbouncer-timeseries-current.json"),
    ]);

    assert_eq!(output.status.code(), Some(2));
    let report: Value = serde_json::from_str(&stdout_utf8(&output))
        .expect("PgBouncer time-series output should be JSON");
    assert_eq!(report["status"], "queue-growing");
    assert_eq!(report["query_rate_per_second"], 20.0);
    assert_eq!(report["current_client_waiting"], 4);
    assert!(report["findings"]
        .as_array()
        .is_some_and(|findings| findings
            .iter()
            .any(|finding| { finding["code"] == "PGBOUNCER_QUEUE_GROWING" })));
}

#[test]
fn docs_telemetry_quality_example_accepts_complete_open_loop_evidence() {
    let output = run_cli(&[
        "--format",
        "json",
        "check",
        "telemetry-quality",
        "--config",
        &fixture("docs/fixtures/telemetry-quality-open-loop.json"),
    ]);

    assert_success(&output, "telemetry quality docs example");
    let report: Value = serde_json::from_str(&stdout_utf8(&output))
        .expect("telemetry quality output should be JSON");
    assert_eq!(report["status"], "valid");
    assert_eq!(report["arrival_model"], "open-loop");
    assert_eq!(report["observed_rate_ratio"], 1.0);
    assert!(report["findings"].as_array().is_some_and(Vec::is_empty));
}

#[test]
fn docs_pool_scale_safety_example_reports_an_allowed_scale_up() {
    let output = run_cli(&[
        "--format",
        "json",
        "check",
        "pool-scale",
        "--quality-config",
        &fixture("docs/fixtures/telemetry-quality-open-loop.json"),
        "--database-max-connections",
        "100",
        "--reserved-connections",
        "10",
        "--safety-margin-connections",
        "10",
        "--replicas",
        "3",
        "--current-total-connections",
        "6",
        "telemetry",
        "--config",
        &fixture("docs/fixtures/telemetry.json"),
        "--current-pool-size",
        "2",
    ]);

    assert_success(&output, "pool scale safety docs example");
    let report: Value = serde_json::from_str(&stdout_utf8(&output))
        .expect("pool scale safety output should be JSON");
    assert_eq!(report["status"], "allowed");
    assert_eq!(report["scale_up_requested"], true);
    assert_eq!(report["replica_count"], 3);
    assert!(report["additional_connections_total"].as_u64().unwrap_or(0) > 0);
    assert_eq!(report["effective_database_capacity"], 80);
}

#[test]
fn docs_database_contention_example_blocks_pool_increase() {
    let output = run_cli(&[
        "--format",
        "json",
        "--warn-exit",
        "check",
        "db-contention",
        "--config",
        &fixture("docs/fixtures/database-contention.json"),
    ]);

    assert_eq!(output.status.code(), Some(2));
    let report: Value = serde_json::from_str(&stdout_utf8(&output))
        .expect("database contention output should be JSON");
    assert_eq!(report["status"], "database-contention");
    assert_eq!(report["dominant_cause"], "lock-contention");
    assert_eq!(report["suppress_pool_increase"], true);
    assert!(report["findings"].as_array().is_some_and(|findings| {
        findings
            .iter()
            .any(|finding| finding["code"] == "LOCK_WAITING_SESSIONS")
    }));
}
