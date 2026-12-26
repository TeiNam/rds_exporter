# 개발

[README](../README.ko.md) · [설정과 운영](configuration.md) · [수집 지표](metrics.md)

## 빌드와 테스트

```bash
cargo build
cargo test
```

테스트는 AWS 를 호출하지 않는다.

## 구조

| 구성 요소 | 파일 | 하는 일 |
|---|---|---|
| `RdsInstanceManager` | `src/aws/rds.rs` | 태그로 대상 인스턴스를 찾고 5분 동안 캐시한다 |
| `CloudWatchCollector` | `src/aws/cloudwatch.rs` | `GetMetricData` 로 지표를 읽고 실패하면 재시도한다 |
| `RdsMetricCollector` | `src/metrics/collector.rs` | 수집 주기를 돌리고 결과를 게시자에게 넘긴다 |
| 지표 목록 | `src/metrics/catalog.rs` | 엔진별로 요청할 지표를 정한다 |
| `PrometheusPublisher` | `src/metrics/prometheus_publisher.rs` | 지표를 Prometheus 형식으로 바꾼다 |
| HTTP 서버 | `src/main.rs` | `/metrics` 와 `/health` 를 제공한다 |

## 지표 추가와 제거

`src/metrics/catalog.rs` 의 엔진별 목록에서 CloudWatch 지표 이름을 넣거나 뺀다. `GetMetricData` 는 요청한 지표 수만큼 과금되므로 필요한 항목만 둔다. 목록을 바꾸면 [수집 지표](metrics.md) 문서도 같이 고친다.

## 게시자 추가

`MetricPublisher` 트레이트를 구현하면 InfluxDB, Graphite 같은 다른 형식으로도 내보낼 수 있다. 구현한 뒤 `src/main.rs` 의 `publishers` 벡터에 넣는다.

```rust
// 예시: InfluxDB 게시자
pub struct InfluxDBPublisher {
    client: InfluxDBClient,
}

#[async_trait]
impl MetricPublisher for InfluxDBPublisher {
    async fn publish(&self, metrics: Vec<MetricPoint>) -> anyhow::Result<()> {
        // InfluxDB로 메트릭 전송 구현
    }

    fn gather(&self) -> Vec<prometheus::proto::MetricFamily> {
        vec![] // Prometheus 전용 메서드이므로 빈 벡터 반환
    }
}
```

## 기여 절차

1. 저장소를 Fork 한다.
2. 브랜치를 만든다. (`git switch -c feature/amazing-feature`)
3. 고치고 `cargo test` 를 통과시킨다.
4. 커밋하고 푸시한 뒤 Pull Request 를 연다.
