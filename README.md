<div align="center">

# rds_exporter

**Amazon RDS and Aurora metrics in Prometheus, picked by tag**

[![License](https://img.shields.io/github/license/TeiNam/rds_exporter)](LICENSE)

![Rust](https://img.shields.io/badge/Rust-1.94+-000000?logo=rust&logoColor=white)
![Amazon CloudWatch](https://img.shields.io/badge/Amazon-CloudWatch-FF4F8B)
![Prometheus](https://img.shields.io/badge/Prometheus-E6522C?logo=prometheus&logoColor=white)

[![Buy Me A Coffee](https://img.shields.io/badge/Buy%20Me%20A%20Coffee-FFDD00?style=for-the-badge&logo=buy-me-a-coffee&logoColor=black)](https://buymeacoffee.com/teinam)

[Quick Start](#quick-start) · [IAM and cost](#iam-permissions-and-cost) · [Configuration](docs/configuration.md) · [Metrics](docs/metrics.md) · [Contributing](#contributing)

**English** · [한국어](README.ko.md) · [日本語](README.ja.md)

<img src="docs/assets/demo.gif" alt="The exporter is started for instances tagged env=prd, then curl on /metrics prints CPU utilization and connection counts for two databases, orders-prd and billing-prd (sample data)" width="800">

</div>

rds_exporter finds the RDS and Aurora instances that carry a tag you choose, reads their CloudWatch metrics, and serves them at `/metrics` for Prometheus.
It is for teams that already run Prometheus and want their databases on the same dashboards and alerts, without listing every instance by hand.

## Why use it

- **New databases show up on their own.** Tag an instance and it is collected within about five minutes. Delete it or remove the tag, and its metrics go away.
- **Each engine gets its own metrics.** Aurora MySQL, Aurora PostgreSQL, RDS MySQL, MariaDB, and PostgreSQL each have a separate list, on top of common ones such as CPU, memory, connections, and I/O.
- **You don't pay for metrics an engine doesn't have.** CloudWatch bills per metric requested, so only metrics the engine publishes are requested.
- **One bad instance doesn't stop the rest.** Failed CloudWatch calls are retried, then only that instance is skipped for the cycle.
- **One binary, no database.** Settings come from YAML files and environment variables.

## Quick Start

You need Rust 1.94.1 or later and AWS credentials with the [permissions below](#iam-permissions-and-cost). Replace the profile, region, and tag with your own.

```bash
git clone https://github.com/TeiNam/rds_exporter.git
cd rds_exporter
export AWS_PROFILE=your-profile
export APP_AWS__REGION=us-east-1
export APP_TARGET__TAG_KEY=env APP_TARGET__TAG_VALUE=prd
cargo run --release
```

In another terminal:

```bash
curl http://localhost:9043/metrics
```

After the first collection you see lines like this (the values are made up):

```text
rds_cpuutilization{availability_zone="us-east-1a",class="db.r8g.large",db_instance_identifier="orders-prd",engine="aurora-mysql",engine_version="8.0.mysql_aurora.3.08.0"} 12.5
```

By default the exporter runs in development mode: it listens only on `127.0.0.1` and looks for `env=dev`. For servers, set `RUN_MODE=production`. See [Configuration](docs/configuration.md) (Korean) for all settings and a Dockerfile.

Then add it to Prometheus:

```yaml
scrape_configs:
  - job_name: rds
    scrape_interval: 60s
    static_configs:
      - targets: ["localhost:9043"]
```

## IAM permissions and cost

```json
{
  "Version": "2012-10-17",
  "Statement": [
    {
      "Effect": "Allow",
      "Action": [
        "rds:DescribeDBInstances",
        "rds:ListTagsForResource",
        "cloudwatch:GetMetricData"
      ],
      "Resource": "*"
    }
  ]
}
```

> [!WARNING]
> `GetMetricData` is a paid API. At $0.01 per 1,000 metrics (us-east-1 and ap-northeast-2, December 2026), collecting 22–32 metrics every 60 seconds costs roughly $9.50–$13.80 per instance per month. Raise `APP_EXPORTER__COLLECTION_INTERVAL` to lower it.

## How it works

<img src="docs/assets/workflow.en.svg" alt="You tag an RDS instance. The exporter finds instances with a matching tag, checking again every 5 minutes. It reads the latest values for that engine from CloudWatch, updates /metrics, and repeats every 60 seconds. Prometheus scrapes and stores the metrics, and Grafana shows charts and alerts." width="800">

Instances without the tag are ignored. `/metrics` always serves the last collected values, so scraping more often does not add AWS calls. Prometheus and Grafana are yours to run; no dashboard is included.

## Documentation

The detailed docs are in Korean.

- [Configuration and operation](docs/configuration.md): settings, AWS authentication, Docker, logs, troubleshooting
- [Metrics](docs/metrics.md): all 45 metrics by engine, with units and labels
- [Development](docs/development.md): code structure, adding metrics or publishers

## Contributing

Issues and pull requests are welcome. See the [development guide](docs/development.md) (Korean) first.

## License

[MIT](LICENSE)
