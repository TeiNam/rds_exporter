// src/aws/cloudwatch.rs
use aws_sdk_cloudwatch::Client;
use aws_sdk_cloudwatch::operation::get_metric_data::GetMetricDataOutput;
use aws_sdk_cloudwatch::primitives::DateTime as SmithyDateTime;
use aws_sdk_cloudwatch::types::{
    Dimension, Metric, MetricDataQuery, MetricDataResult, MetricStat, ScanBy,
};
use std::time::{Duration, SystemTime};
use thiserror::Error;
use tokio::time::sleep;
use tracing::{info, warn};

#[derive(Error, Debug)]
pub enum CloudWatchError {
    #[error("잘못된 매개변수: {0}")]
    InvalidParameter(String),

    #[error("타임아웃: {0}")]
    Timeout(String),

    #[error("재시도 횟수 초과: {0}")]
    RetryExhausted(String),
}

pub type Result<T> = std::result::Result<T, CloudWatchError>;

#[derive(Debug, Clone)]
pub struct MetricConfig {
    pub period: i32,
    pub stat: String,
    pub retry_attempts: u32,
    pub retry_delay: Duration,
}

impl Default for MetricConfig {
    fn default() -> Self {
        Self {
            period: 60,
            stat: "Average".to_string(),
            retry_attempts: 3,
            retry_delay: Duration::from_secs(1),
        }
    }
}

pub struct CloudWatchCollector {
    client: Client,
    config: MetricConfig,
}

impl CloudWatchCollector {
    pub fn new(client: Client, config: MetricConfig) -> Self {
        Self { client, config }
    }

    pub async fn collect_all_metrics(
        &mut self,
        metrics: Vec<(&str, &str, &str, &str)>,
        start_time: SystemTime,
        end_time: SystemTime,
    ) -> Result<Vec<(String, f64)>> {
        let mut queries = Vec::with_capacity(metrics.len());
        let metric_names: Vec<String> = metrics.iter().map(|m| m.1.to_string()).collect();

        for (idx, (namespace, metric_name, dimension_name, dimension_value)) in
            metrics.into_iter().enumerate()
        {
            let metric_stat =
                self.build_metric_stat(namespace, metric_name, dimension_name, dimension_value)?;
            let query = MetricDataQuery::builder()
                .id(format!("m{}", idx))
                .metric_stat(metric_stat)
                .return_data(true)
                .build();
            queries.push(query);
        }

        let response = self.call_with_retry(start_time, end_time, queries).await?;
        Ok(latest_values(&metric_names, response.metric_data_results()))
    }

    fn build_metric_stat(
        &self,
        namespace: &str,
        metric_name: &str,
        dimension_name: &str,
        dimension_value: &str,
    ) -> Result<MetricStat> {
        if namespace.is_empty() || metric_name.is_empty() {
            return Err(CloudWatchError::InvalidParameter(
                "namespace와 metric_name은 비어있을 수 없습니다.".to_string(),
            ));
        }

        Ok(MetricStat::builder()
            .metric(
                Metric::builder()
                    .namespace(namespace)
                    .metric_name(metric_name)
                    .dimensions(
                        Dimension::builder()
                            .name(dimension_name)
                            .value(dimension_value)
                            .build(),
                    )
                    .build(),
            )
            .period(self.config.period)
            .stat(&self.config.stat)
            .build())
    }

    async fn call_with_retry(
        &self,
        start_time: SystemTime,
        end_time: SystemTime,
        queries: Vec<MetricDataQuery>,
    ) -> Result<GetMetricDataOutput> {
        let mut attempts = 0;
        let mut last_error_message = String::new();

        let start_smithy = SmithyDateTime::from(start_time);
        let end_smithy = SmithyDateTime::from(end_time);

        while attempts < self.config.retry_attempts {
            match tokio::time::timeout(
                Duration::from_secs(30),
                self.client
                    .get_metric_data()
                    .start_time(start_smithy)
                    .end_time(end_smithy)
                    .scan_by(ScanBy::TimestampDescending)
                    .set_metric_data_queries(Some(queries.clone()))
                    .send(),
            )
            .await
            {
                Ok(result) => match result {
                    Ok(response) => {
                        if attempts > 0 {
                            info!("재시도 성공 (시도 횟수: {})", attempts + 1);
                        }
                        return Ok(response);
                    }
                    Err(err) => {
                        last_error_message = format!("{:?}", err);
                        warn!(
                            "API 호출 실패 (시도 횟수: {}): {}",
                            attempts + 1,
                            last_error_message
                        );
                    }
                },
                Err(_) => {
                    last_error_message = "API 호출 타임아웃".to_string();
                    warn!("API 호출 타임아웃 (시도 횟수: {})", attempts + 1);
                    return Err(CloudWatchError::Timeout(last_error_message));
                }
            }

            attempts += 1;
            if attempts < self.config.retry_attempts {
                sleep(self.config.retry_delay).await;
            }
        }

        Err(CloudWatchError::RetryExhausted(format!(
            "최대 재시도 횟수({})를 초과했습니다: {}",
            self.config.retry_attempts, last_error_message
        )))
    }
}

/// 메트릭별 최신 값만 추출합니다. 결과는 최신순(TimestampDescending)이어야 합니다.
fn latest_values(metric_names: &[String], results: &[MetricDataResult]) -> Vec<(String, f64)> {
    results
        .iter()
        .filter_map(|result| {
            // 응답 순서는 보장되지 않으므로 쿼리 id("m{idx}")로 메트릭을 찾는다
            let idx: usize = result.id()?.strip_prefix('m')?.parse().ok()?;
            Some((metric_names.get(idx)?.clone(), *result.values().first()?))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use aws_sdk_cloudwatch::config::{BehaviorVersion, Config};

    #[tokio::test]
    async fn test_invalid_parameters() {
        let conf = Config::builder()
            .behavior_version(BehaviorVersion::latest())
            .build();
        let mut collector =
            CloudWatchCollector::new(Client::from_conf(conf), MetricConfig::default());

        let result = collector
            .collect_all_metrics(
                vec![(
                    "",
                    "CPUUtilization",
                    "DBInstanceIdentifier",
                    "test-instance",
                )],
                SystemTime::now() - Duration::from_secs(300),
                SystemTime::now(),
            )
            .await;

        assert!(matches!(result, Err(CloudWatchError::InvalidParameter(_))));
    }

    #[test]
    fn test_latest_values_match_by_id_and_take_newest() {
        let result = |id: &str, values: &[f64]| {
            MetricDataResult::builder()
                .id(id)
                .set_values(Some(values.to_vec()))
                .build()
        };
        let names = ["A", "B", "C"].map(String::from);

        // 응답 순서가 요청과 달라도 id로 매칭하고, 데이터가 없는 메트릭은 건너뛴다
        let latest = latest_values(
            &names,
            &[
                result("m2", &[9.0, 1.0]),
                result("m1", &[]),
                result("m0", &[5.0]),
            ],
        );

        assert_eq!(latest, [("C".to_string(), 9.0), ("A".to_string(), 5.0)]);
    }
}
