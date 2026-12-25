// src/metrics/catalog.rs
// 엔진별 CloudWatch 메트릭 목록. 요청한 메트릭 수만큼 과금되므로 제공되는 항목만 넣는다.
// https://docs.aws.amazon.com/AmazonRDS/latest/UserGuide/rds-metrics.html
// https://docs.aws.amazon.com/AmazonRDS/latest/AuroraUserGuide/Aurora.AuroraMonitoring.Metrics.html

const COMMON: &[&str] = &[
    "CPUUtilization",
    "CPUCreditBalance", // t 계열만 제공
    "FreeableMemory",
    "SwapUsage",
    "DatabaseConnections",
    "ReadIOPS",
    "WriteIOPS",
    "ReadLatency",
    "WriteLatency",
    "ReadThroughput",
    "WriteThroughput",
    "DiskQueueDepth",
    "NetworkReceiveThroughput",
    "NetworkTransmitThroughput",
    // Performance Insights가 켜진 인스턴스만 제공
    "DBLoad",
    "DBLoadCPU",
    "DBLoadNonCPU",
];

const AURORA: &[&str] = &[
    "FreeLocalStorage",
    "BufferCacheHitRatio",
    "Deadlocks",
    "CommitLatency", // 밀리초
    "CommitThroughput",
    "AuroraReplicaLag", // 밀리초, 복제본만 제공
];

const AURORA_MYSQL: &[&str] = &[
    "Queries",
    "ActiveTransactions",
    "BlockedTransactions",
    "SelectLatency", // 밀리초
    "DMLLatency",    // 밀리초
    "RowLockTime",   // 밀리초
    "RollbackSegmentHistoryListLength",
    "AuroraMemoryHealthState", // 0 정상, 5 보통 압박, 10 심각
    "LoginFailures",
];

const AURORA_POSTGRESQL: &[&str] = &["MaximumUsedTransactionIDs", "OldestReplicationSlotLag"];

const RDS: &[&str] = &[
    "FreeStorageSpace",
    "BurstBalance", // gp2만 제공
    "EBSIOBalance%",
    "EBSByteBalance%",
    "ReplicaLag", // 초, 읽기 복제본만 제공
];

const RDS_MYSQL: &[&str] = &["BinLogDiskUsage", "ConnectionAttempts"];

const RDS_MARIADB: &[&str] = &["BinLogDiskUsage"];

const RDS_POSTGRESQL: &[&str] = &[
    "MaximumUsedTransactionIDs",
    "OldestReplicationSlotLag",
    "ReplicationSlotDiskUsage",
    "TransactionLogsDiskUsage",
    "TransactionLogsGeneration",
    "CheckpointLag",
];

/// 엔진이 제공하는 메트릭 이름을 반환합니다. 모르는 엔진은 RDS 공통 항목만 수집합니다.
pub fn metrics_for(engine: &str) -> Vec<&'static str> {
    let groups = match engine {
        "aurora-mysql" => [COMMON, AURORA, AURORA_MYSQL],
        "aurora-postgresql" => [COMMON, AURORA, AURORA_POSTGRESQL],
        "mysql" => [COMMON, RDS, RDS_MYSQL],
        "mariadb" => [COMMON, RDS, RDS_MARIADB],
        "postgres" => [COMMON, RDS, RDS_POSTGRESQL],
        _ => [COMMON, RDS, &[]],
    };
    groups.concat()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn test_each_engine_gets_only_its_own_metrics_without_duplicates() {
        // (엔진, 있어야 할 메트릭, 없어야 할 메트릭)
        let cases = [
            ("aurora-mysql", "Queries", "FreeStorageSpace"),
            ("aurora-postgresql", "FreeLocalStorage", "Queries"),
            ("mysql", "ConnectionAttempts", "Deadlocks"),
            ("mariadb", "ReplicaLag", "ConnectionAttempts"),
            ("postgres", "CheckpointLag", "AuroraReplicaLag"),
            ("oracle-ee", "FreeStorageSpace", "BinLogDiskUsage"),
        ];

        for (engine, included, excluded) in cases {
            let metrics = metrics_for(engine);
            assert!(metrics.contains(&included), "{engine}: {included} 누락");
            assert!(!metrics.contains(&excluded), "{engine}: {excluded} 포함됨");
            let unique: HashSet<_> = metrics.iter().collect();
            assert_eq!(unique.len(), metrics.len(), "{engine}: 중복 메트릭");
        }
    }
}
