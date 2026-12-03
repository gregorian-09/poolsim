# Proxy Capacity Planning

Use `poolsim plan proxy` or `POST /v1/plan/proxy` to estimate how session
pinning and transaction traffic use a proxy's database-side pool. The checked-in
request is `docs/fixtures/proxy-capacity.json`, validated by
`docs/schemas/proxy-capacity.schema.json`.

Pinned clients are rounded up to dedicated backend connections. Remaining pool
slots serve unpinned transactions. Their offered backend demand uses Little's
Law (`transactions/second × mean transaction duration`); Erlang-C estimates
mean and p99 borrowing wait for this unpinned workload. The wait estimate uses
the transaction duration as an exponential mean service time, so treat it as a
planning approximation and compare it with measured proxy wait telemetry.

The report compares total estimated backend demand to the proxy pool and, when
provided, a database backend budget. It also checks an optional proxy client
limit. Missing database budget returns `needs-review`. Ratios at or above 80%
warn, while demand at or above pool capacity, exceeded limits, or all slots
pinned with remaining transaction traffic are critical. A zero transaction
rate has zero borrow wait; positive transaction traffic with no shareable slots
returns null wait estimates because the queue cannot be served.

The Rust API is `poolsim_core::proxy_capacity::plan_proxy_capacity`, taking
`ProxyCapacityInput` and returning `ProxyCapacityReport`. The report includes
`ProxyCapacityStatus`, pinned and shareable slot counts, estimated demand,
utilization, wait estimates, limit results, and findings. These estimates do not
model transaction-duration variance, bursts, or proxy-specific scheduling.
