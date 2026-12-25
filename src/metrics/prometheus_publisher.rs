// src/metrics/prometheus_publisher.rs
use crate::metrics::collector::{MetricPoint, MetricPublisher};
use async_trait::async_trait;
use prometheus::{GaugeVec, Opts, Registry};
use std::collections::HashMap;
use std::sync::{Arc, PoisonError, RwLock};
use tracing::debug;

#[derive(Clone, Default)]
pub struct PrometheusPublisher {
    registry: Arc<RwLock<Registry>>,
}

impl PrometheusPublisher {
    pub fn new() -> Self {
        Self::default()
    }

    fn create_metric_name(&self, metric: &MetricPoint) -> String {
        // "EBSIOBalance%"의 %는 Prometheus 이름에 쓸 수 없다
        let name = metric.metric_name.to_lowercase().replace('%', "_percent");
        format!("rds_{name}")
    }
}

#[async_trait]
impl MetricPublisher for PrometheusPublisher {
    async fn publish(&self, metrics: Vec<MetricPoint>) -> anyhow::Result<()> {
        // 삭제된 인스턴스의 값이 남지 않도록 매 주기 새 레지스트리를 만들어 교체한다
        let registry = Registry::new();
        let mut gauges: HashMap<String, GaugeVec> = HashMap::new();

        for metric in &metrics {
            let name = self.create_metric_name(metric);
            // HashMap 순서는 매번 다르므로 레이블은 위치가 아니라 이름으로 매칭한다
            let labels: HashMap<&str, &str> = metric
                .additional_tags
                .iter()
                .map(|(k, v)| (k.as_str(), v.as_str()))
                .collect();

            if !gauges.contains_key(&name) {
                let label_names: Vec<&str> = labels.keys().copied().collect();
                let opts = Opts::new(&name, format!("RDS metric: {name}"));
                let gauge = GaugeVec::new(opts, &label_names)?;
                registry.register(Box::new(gauge.clone()))?;
                gauges.insert(name.clone(), gauge);
            }
            gauges[&name].get_metric_with(&labels)?.set(metric.value);
        }

        *self
            .registry
            .write()
            .unwrap_or_else(PoisonError::into_inner) = registry;
        debug!("Prometheus 메트릭 발행 완료: {} 개", metrics.len());
        Ok(())
    }

    fn gather(&self) -> Vec<prometheus::proto::MetricFamily> {
        self.registry
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .gather()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metrics::catalog::metrics_for;

    fn point(id: &str) -> MetricPoint {
        let tags = [
            ("db_instance_identifier", id),
            ("engine", "mysql"),
            ("engine_version", "8.4"),
            ("class", "db.r8g.large"),
            ("availability_zone", ""),
        ];
        MetricPoint {
            value: 1.0,
            metric_name: "CPUUtilization".to_string(),
            additional_tags: tags.map(|(k, v)| (k.to_string(), v.to_string())).into(),
        }
    }

    fn instance_ids(publisher: &PrometheusPublisher) -> Vec<String> {
        publisher
            .gather()
            .iter()
            .flat_map(|family| family.get_metric())
            .flat_map(|metric| metric.get_label())
            .filter(|label| label.name() == "db_instance_identifier")
            .map(|label| label.value().to_string())
            .collect()
    }

    #[tokio::test]
    async fn test_labels_stay_matched_and_removed_instances_disappear() {
        let publisher = PrometheusPublisher::new();
        let ids: Vec<String> = (0..10).map(|i| format!("db-{i}")).collect();

        publisher
            .publish(ids.iter().map(|id| point(id)).collect())
            .await
            .unwrap();
        assert_eq!(instance_ids(&publisher), ids);

        publisher.publish(vec![point("db-3")]).await.unwrap();
        assert_eq!(instance_ids(&publisher), ["db-3"]);
    }

    #[tokio::test]
    async fn test_every_catalog_metric_has_a_valid_prometheus_name() {
        for engine in ["aurora-mysql", "aurora-postgresql", "mysql", "postgres"] {
            let names = metrics_for(engine);
            let publisher = PrometheusPublisher::new();
            let points = names.iter().map(|name| MetricPoint {
                metric_name: name.to_string(),
                ..point("db")
            });

            publisher.publish(points.collect()).await.unwrap();
            assert_eq!(publisher.gather().len(), names.len());
        }

        let percent = MetricPoint {
            metric_name: "EBSIOBalance%".to_string(),
            ..point("db")
        };
        assert_eq!(
            PrometheusPublisher::new().create_metric_name(&percent),
            "rds_ebsiobalance_percent"
        );
    }
}
