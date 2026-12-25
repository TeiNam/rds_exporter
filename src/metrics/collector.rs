// src/metrics/collector.rs
use crate::aws::cloudwatch::CloudWatchCollector;
use crate::aws::rds::RdsInstanceManager;
use crate::metrics::catalog::metrics_for;
use async_trait::async_trait;
use std::collections::HashMap;
use std::time::{Duration, SystemTime};
use tracing::{debug, error, info, warn};

/// CPU 크레딧처럼 5분마다 나오는 메트릭도 잡히도록 여유 있게 조회한다 (최신 값만 사용)
const LOOKBACK: Duration = Duration::from_secs(10 * 60);

#[derive(Debug, Clone)]
pub struct MetricPoint {
    pub value: f64,
    pub metric_name: String,
    pub additional_tags: HashMap<String, String>,
}

#[async_trait]
pub trait MetricPublisher: Send + Sync {
    async fn publish(&self, metrics: Vec<MetricPoint>) -> anyhow::Result<()>;
    fn gather(&self) -> Vec<prometheus::proto::MetricFamily>;
}

pub struct RdsMetricCollector {
    cloudwatch: CloudWatchCollector,
    rds_manager: RdsInstanceManager,
    publishers: Vec<Box<dyn MetricPublisher>>,
    collection_interval: Duration,
}

impl RdsMetricCollector {
    pub fn new(
        cloudwatch: CloudWatchCollector,
        rds_manager: RdsInstanceManager,
        publishers: Vec<Box<dyn MetricPublisher>>,
        collection_interval: Duration,
    ) -> Self {
        Self {
            cloudwatch,
            rds_manager,
            publishers,
            collection_interval,
        }
    }

    pub async fn start_collection(&mut self) -> anyhow::Result<()> {
        loop {
            match self.collect_and_publish().await {
                Ok(_) => info!("메트릭 수집 및 발행 완료"),
                Err(e) => error!("메트릭 수집 중 오류 발생: {}", e),
            }
            tokio::time::sleep(self.collection_interval).await;
        }
    }

    async fn collect_and_publish(&mut self) -> anyhow::Result<()> {
        let instances = self.rds_manager.get_prd_instances().await?;
        debug!("수집 대상 인스턴스 조회: {} 개", instances.len());

        let mut all_metrics = Vec::new();
        let end_time = SystemTime::now();
        let start_time = end_time - LOOKBACK;

        for instance in instances {
            let instance_id = instance.db_instance_identifier().unwrap_or_default();
            let engine = instance.engine().unwrap_or_default();
            let tags = self.get_instance_tags(&instance);

            debug!(
                "인스턴스 처리 시작 - ID: {}, 엔진: {}, 태그: {:?}",
                instance_id, engine, tags
            );

            let metrics_to_collect = metrics_for(engine);

            debug!(
                "수집할 메트릭 목록 ({:?}): {:?}",
                engine, metrics_to_collect
            );

            let metric_tuples: Vec<(&str, &str, &str, &str)> = metrics_to_collect
                .iter()
                .map(|metric_name| ("AWS/RDS", *metric_name, "DBInstanceIdentifier", instance_id))
                .collect();

            match self
                .cloudwatch
                .collect_all_metrics(metric_tuples, start_time, end_time)
                .await
            {
                Ok(values) => {
                    debug!(
                        "메트릭 데이터 수신 - 인스턴스: {}, 메트릭 수: {}",
                        instance_id,
                        values.len()
                    );
                    all_metrics.extend(values.into_iter().map(|(metric_name, value)| {
                        MetricPoint {
                            value,
                            metric_name,
                            additional_tags: tags.clone(),
                        }
                    }));
                }
                Err(e) => {
                    warn!("메트릭 수집 실패 (인스턴스: {}): {}", instance_id, e);
                    continue;
                }
            }
        }

        debug!("전체 수집된 메트릭 수: {}", all_metrics.len());

        for publisher in &self.publishers {
            if let Err(e) = publisher.publish(all_metrics.clone()).await {
                error!("메트릭 발행 실패: {}", e);
            }
        }

        Ok(())
    }

    fn get_instance_tags(
        &self,
        instance: &aws_sdk_rds::types::DbInstance,
    ) -> HashMap<String, String> {
        // 같은 메트릭의 레이블 집합은 항상 같아야 하므로 값이 없으면 빈 문자열로 채운다
        [
            ("db_instance_identifier", instance.db_instance_identifier()),
            ("engine", instance.engine()),
            ("engine_version", instance.engine_version()),
            ("class", instance.db_instance_class()),
            ("availability_zone", instance.availability_zone()),
        ]
        .into_iter()
        .map(|(key, value)| (key.to_string(), value.unwrap_or_default().to_string()))
        .collect()
    }
}
