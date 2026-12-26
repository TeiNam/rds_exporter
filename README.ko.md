<div align="center">

# rds_exporter

**태그만 달면 Amazon RDS·Aurora 지표가 Prometheus에 들어온다**

[![License](https://img.shields.io/github/license/TeiNam/rds_exporter)](LICENSE)

![Rust](https://img.shields.io/badge/Rust-1.94+-000000?logo=rust&logoColor=white)
![Amazon CloudWatch](https://img.shields.io/badge/Amazon-CloudWatch-FF4F8B)
![Prometheus](https://img.shields.io/badge/Prometheus-E6522C?logo=prometheus&logoColor=white)

[![Buy Me A Coffee](https://img.shields.io/badge/Buy%20Me%20A%20Coffee-FFDD00?style=for-the-badge&logo=buy-me-a-coffee&logoColor=black)](https://buymeacoffee.com/teinam)

[Quick Start](#quick-start) · [IAM과 비용](#iam-권한과-비용) · [설정](docs/configuration.md) · [수집 지표](docs/metrics.md) · [기여](#기여)

[English](README.md) · **한국어** · [日本語](README.ja.md)

<img src="docs/assets/demo.gif" alt="env=prd 태그를 대상으로 exporter 를 실행한 뒤 /metrics 를 curl 로 읽어 orders-prd 와 billing-prd 두 DB 의 CPU 사용률과 연결 수를 보는 과정(예시 데이터)" width="800">

</div>

rds_exporter 는 지정한 태그가 달린 RDS·Aurora 인스턴스를 찾아 CloudWatch 지표를 읽고, Prometheus 가 가져갈 수 있게 `/metrics` 로 내보낸다.
이미 Prometheus 를 쓰는 팀이 인스턴스를 일일이 적지 않고도 DB 를 같은 대시보드와 알림에서 보려고 할 때 쓴다.

## 무엇이 좋은가

- **새 DB 가 알아서 나타난다.** 인스턴스에 태그를 달면 5분쯤 안에 수집을 시작한다. 인스턴스를 지우거나 태그를 떼면 지표도 사라진다.
- **엔진마다 필요한 지표를 본다.** CPU·메모리·연결 수·I/O 같은 공통 지표에 더해 Aurora MySQL, Aurora PostgreSQL, RDS MySQL, MariaDB, PostgreSQL 별 목록이 따로 있다.
- **엔진에 없는 지표에는 돈을 쓰지 않는다.** CloudWatch 는 요청한 지표 수만큼 과금하므로 그 엔진이 제공하는 항목만 요청한다.
- **한 인스턴스가 실패해도 나머지는 계속 수집한다.** CloudWatch 호출이 실패하면 재시도하고, 그래도 안 되면 그 인스턴스만 이번 주기에서 뺀다.
- **바이너리 하나로 돌고 DB 가 필요 없다.** 설정은 YAML 파일과 환경 변수로 한다.

## Quick Start

Rust 1.94.1 이상과 [아래 권한](#iam-권한과-비용)이 있는 AWS 자격 증명이 필요하다. 프로필, 리전, 태그는 자신의 값으로 바꾼다.

```bash
git clone https://github.com/TeiNam/rds_exporter.git
cd rds_exporter
export AWS_PROFILE=your-profile
export APP_AWS__REGION=us-east-1
export APP_TARGET__TAG_KEY=env APP_TARGET__TAG_VALUE=prd
cargo run --release
```

다른 터미널에서 확인한다.

```bash
curl http://localhost:9043/metrics
```

첫 수집이 끝나면 이런 줄이 보인다(값은 예시다).

```text
rds_cpuutilization{availability_zone="us-east-1a",class="db.r8g.large",db_instance_identifier="orders-prd",engine="aurora-mysql",engine_version="8.0.mysql_aurora.3.08.0"} 12.5
```

기본은 development 모드라서 `127.0.0.1` 에서만 받고 `env=dev` 태그를 찾는다. 서버에서는 `RUN_MODE=production` 을 지정한다. 전체 설정과 Dockerfile 은 [설정 문서](docs/configuration.md)에 있다.

이제 Prometheus 에 추가한다.

```yaml
scrape_configs:
  - job_name: rds
    scrape_interval: 60s
    static_configs:
      - targets: ["localhost:9043"]
```

## IAM 권한과 비용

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
> `GetMetricData` 는 유료 API 다. 지표 1,000개당 $0.01(us-east-1·ap-northeast-2, 2026년 12월 기준)이므로, 60초마다 지표 22–32개를 수집하면 인스턴스 하나에 한 달 약 $9.50–$13.80 가 든다. `APP_EXPORTER__COLLECTION_INTERVAL` 을 늘리면 줄어든다.

## 동작 흐름

<img src="docs/assets/workflow.ko.svg" alt="RDS 인스턴스에 태그를 단다. exporter 가 태그가 일치하는 인스턴스를 찾고 5분마다 다시 확인한다. 엔진에 맞는 지표의 최신 값을 CloudWatch 에서 읽어 /metrics 를 갱신하고 60초마다 반복한다. Prometheus 가 지표를 스크랩해 저장하고 Grafana 가 대시보드와 알림으로 보여 준다." width="800">

태그가 없는 인스턴스는 무시한다. `/metrics` 는 마지막으로 수집한 값을 돌려주므로 더 자주 스크랩해도 AWS 호출은 늘지 않는다. Prometheus 와 Grafana 는 직접 운영해야 하고, 대시보드는 들어 있지 않다.

## 문서

- [설정과 운영](docs/configuration.md): 설정 항목, AWS 인증, Docker, 로그, 문제 해결
- [수집 지표](docs/metrics.md): 엔진별 지표 45개와 단위, 레이블
- [개발](docs/development.md): 코드 구조, 지표와 게시자 추가

## 기여

이슈와 Pull Request 를 환영한다. 먼저 [개발 문서](docs/development.md)를 읽는다.

## 라이선스

[MIT](LICENSE)
