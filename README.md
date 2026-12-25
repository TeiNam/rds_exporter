# 📊 RDS Exporter

![Rust](https://img.shields.io/badge/Rust-1.94+-orange.svg)
![AWS](https://img.shields.io/badge/AWS-CloudWatch-yellow.svg)
![Prometheus](https://img.shields.io/badge/Prometheus-3.x-red.svg)
![License](https://img.shields.io/badge/License-MIT-green.svg)

AWS RDS 인스턴스의 CloudWatch 메트릭을 수집하여 Prometheus 형식으로 제공하는 Rust 기반 exporter입니다.

## ✨ 주요 기능

- **AWS RDS 인스턴스 자동 탐색**: 태그 기반으로 모니터링할 RDS 인스턴스 필터링
- **포괄적인 메트릭 수집**: CPU, 메모리, 디스크, 네트워크, 데이터베이스 특화 메트릭 등 다양한 메트릭 수집
- **DB 엔진별 특화 메트릭**: MySQL, PostgreSQL 등 각 데이터베이스 엔진에 최적화된 메트릭 수집
- **Prometheus 호환 엔드포인트**: 표준 Prometheus 형식의 메트릭 제공
- **유연한 설정**: 환경 변수, 설정 파일, 실행 모드(development/production)를 통한 세밀한 설정
- **강화된 오류 처리**: 재시도 메커니즘, 캐싱, 타임아웃 처리
- **상태 확인 엔드포인트**: 애플리케이션 헬스 체크 지원

## 🖥️ 시스템 요구사항

- Rust 개발 환경 (1.94.1 이상 필요)
- AWS 계정 및 적절한 권한을 가진 IAM 사용자 또는 역할
- RDS 인스턴스에 접근 가능한 네트워크 환경

## 📥 설치 방법

### 소스에서 빌드

```bash
# 저장소 클론
git clone https://github.com/yourusername/rds_exporter.git
cd rds_exporter

# 릴리스 빌드
cargo build --release

# 실행 파일은 target/release/rds_exporter에 생성됩니다
```

### Docker로 실행 (Dockerfile 예시)

```dockerfile
FROM rust:1-slim-trixie AS builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:trixie-slim
# AWS HTTPS 호출에 루트 인증서가 필요
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
# 설정 파일은 작업 디렉터리 기준 config/ 에서 읽음
WORKDIR /etc/rds_exporter
ENV RUN_MODE=production
COPY --from=builder /app/target/release/rds_exporter /usr/local/bin/
COPY --from=builder /app/config /etc/rds_exporter/config
EXPOSE 9043
CMD ["rds_exporter"]
```

## ⚙️ 설정 방법

RDS Exporter는 계층적 설정 시스템을 사용합니다:

1. 기본 설정 (`config/default.yaml`)
2. 환경별 설정 (`config/[development|production].yaml`)
3. 환경 변수 (최우선 적용)

### 설정 파일 구조

```yaml
aws:
  region: ap-northeast-2
  credentials:
    profile: your-sso-profile  # 선택 사항 (없으면 AWS_PROFILE, IAM Role 등 기본 자격 증명 체인 사용)

exporter:
  host: "0.0.0.0"
  port: 9043
  collection_interval: 60  # 초 단위

target:
  tag_key: "env"
  tag_value: "prd"

cloudwatch:
  period: 60  # 초 단위
  stat: "Average"
  retry_attempts: 3
  retry_delay: 1  # 초 단위
```

### 환경 변수

중첩된 키는 밑줄 두 개(`__`)로 구분합니다. 예: `exporter.port` → `APP_EXPORTER__PORT`

| 환경 변수 | 설명 | 기본값 |
|-----------|------|--------|
| RUN_MODE | 실행 모드 (development/production) | development |
| APP_AWS__REGION | AWS 리전 | ap-northeast-2 |
| APP_AWS__CREDENTIALS__PROFILE | AWS 프로필 | - |
| APP_EXPORTER__HOST | 메트릭 서버 호스트 | 0.0.0.0 |
| APP_EXPORTER__PORT | 메트릭 서버 포트 | 9043 |
| APP_EXPORTER__COLLECTION_INTERVAL | 메트릭 수집 주기 (초) | 60 |
| APP_TARGET__TAG_KEY | 대상 RDS 인스턴스 태그 키 | env |
| APP_TARGET__TAG_VALUE | 대상 RDS 인스턴스 태그 값 | prd |
| APP_CLOUDWATCH__PERIOD | CloudWatch 메트릭 기간 (초) | 60 |
| APP_CLOUDWATCH__STAT | CloudWatch 통계 (Average, Sum 등) | Average |
| APP_CLOUDWATCH__RETRY_ATTEMPTS | 재시도 횟수 | 3 |
| APP_CLOUDWATCH__RETRY_DELAY | 재시도 지연 시간 (초) | 1 |

## 🔐 인증 방식

### 로컬 개발 환경

#### 1. 환경 변수 사용
```bash
export AWS_ACCESS_KEY_ID=your_access_key
export AWS_SECRET_ACCESS_KEY=your_secret_key
export AWS_REGION=ap-northeast-2
```

#### 2. AWS CLI 프로필 사용
```bash
# ~/.aws/credentials 파일 설정
[default]
aws_access_key_id = your_access_key
aws_secret_access_key = your_secret_key

# ~/.aws/config 파일 설정
[default]
region = ap-northeast-2
```

#### 3. AWS SSO 사용 시
```bash
# AWS SSO 로그인
aws sso login --profile your-profile-name

# 프로필 지정하여 실행
RUN_MODE=development AWS_PROFILE=your-profile-name cargo run
```

### 프로덕션 환경

1. **ECS/EKS의 경우**: Task/Pod에 적절한 IAM Role 할당
2. **EC2의 경우**: 인스턴스에 IAM Role 할당
3. **온프레미스의 경우**: IAM User 자격 증명 사용

## 👮 필요한 IAM 권한

```json
{
    "Version": "2012-10-17",
    "Statement": [
        {
            "Effect": "Allow",
            "Action": [
                "rds:DescribeDBInstances",
                "rds:ListTagsForResource",
                "cloudwatch:GetMetricData",
                "cloudwatch:GetMetricStatistics"
            ],
            "Resource": "*"
        }
    ]
}
```

## 🚀 실행 방법

### 개발 환경에서 실행

```bash
# 개발 모드로 실행
RUN_MODE=development cargo run

# 특정 설정 오버라이드
APP_EXPORTER__PORT=9044 APP_AWS__REGION=ap-northeast-1 cargo run
```

### 프로덕션 환경에서 실행

```bash
# 프로덕션 모드로 실행
RUN_MODE=production ./target/release/rds_exporter

# 또는 환경 변수 지정
RUN_MODE=production APP_TARGET__TAG_VALUE=prod ./target/release/rds_exporter
```

## 🌐 API 엔드포인트

- **`/metrics`**: Prometheus 형식의 메트릭 제공
- **`/health`**: 애플리케이션 상태 확인 (200 OK 응답 = 정상)

## 📈 수집되는 메트릭

엔진이 제공하는 항목만 CloudWatch에 요청하며, 해당 인스턴스에 값이 없는 메트릭은 출력되지 않습니다.

### 공통 메트릭
- `rds_cpuutilization`: CPU 사용률 (%)
- `rds_cpucreditbalance`: 남은 CPU 크레딧 (t 계열만)
- `rds_freeablememory`: 사용 가능한 메모리 (바이트)
- `rds_swapusage`: 스왑 사용량 (바이트)
- `rds_databaseconnections`: 데이터베이스 연결 수
- `rds_readiops`, `rds_writeiops`: 초당 읽기/쓰기 I/O 작업 수
- `rds_readlatency`, `rds_writelatency`: 읽기/쓰기 지연 시간 (초)
- `rds_readthroughput`, `rds_writethroughput`: 읽기/쓰기 처리량 (바이트/초)
- `rds_diskqueuedepth`: 디스크 대기열 깊이
- `rds_networkreceivethroughput`, `rds_networktransmitthroughput`: 수신/송신 네트워크 처리량 (바이트/초)
- `rds_dbload`, `rds_dbloadcpu`, `rds_dbloadnoncpu`: DB 부하 (평균 활성 세션 수, Performance Insights 필요)

### Aurora 공통
- `rds_freelocalstorage`: 사용 가능한 로컬 스토리지 (바이트)
- `rds_buffercachehitratio`: 버퍼 캐시 히트율 (%)
- `rds_deadlocks`: 초당 데드락 수
- `rds_commitlatency`: 커밋 지연 시간 (밀리초)
- `rds_committhroughput`: 초당 커밋 수
- `rds_aurorareplicalag`: 복제 지연 시간 (밀리초, 복제본만)

### Aurora MySQL
- `rds_queries`: 초당 쿼리 수
- `rds_activetransactions`: 초당 활성 트랜잭션 수 (3.08 미만은 `innodb_monitor_enable='all'` 필요)
- `rds_blockedtransactions`: 초당 차단된 트랜잭션 수
- `rds_selectlatency`, `rds_dmllatency`: SELECT/DML 지연 시간 (밀리초)
- `rds_rowlocktime`: 행 잠금 획득에 걸린 시간 (밀리초)
- `rds_rollbacksegmenthistorylistlength`: 정리되지 않은 undo 로그 수
- `rds_auroramemoryhealthstate`: 메모리 상태 (0 정상, 5 보통 압박, 10 심각, 3.06.1 이상)
- `rds_loginfailures`: 초당 로그인 실패 수

### Aurora PostgreSQL
- `rds_maximumusedtransactionids`: 가장 오래된 미정리 트랜잭션 ID의 나이 (약 21억에 도달하면 쓰기 중단)
- `rds_oldestreplicationslotlag`: 가장 뒤처진 복제 슬롯의 지연 (바이트)

### RDS 공통 (Aurora 제외)
- `rds_freestoragespace`: 사용 가능한 스토리지 공간 (바이트)
- `rds_burstbalance`: gp2 버스트 크레딧 잔량 (%)
- `rds_ebsiobalance_percent`, `rds_ebsbytebalance_percent`: EBS I/O·처리량 크레딧 잔량 (%)
- `rds_replicalag`: 읽기 복제본 지연 시간 (초)

### RDS MySQL / MariaDB
- `rds_binlogdiskusage`: 바이너리 로그 용량 (바이트)
- `rds_connectionattempts`: 접속 시도 수 (MySQL만)

### RDS PostgreSQL
- `rds_maximumusedtransactionids`: 사용된 최대 트랜잭션 ID
- `rds_oldestreplicationslotlag`: 가장 뒤처진 복제 슬롯의 지연 (바이트)
- `rds_replicationslotdiskusage`: 복제 슬롯 파일 용량 (바이트)
- `rds_transactionlogsdiskusage`: 트랜잭션 로그 용량 (바이트)
- `rds_transactionlogsgeneration`: 초당 트랜잭션 로그 생성량 (바이트/초)
- `rds_checkpointlag`: 마지막 체크포인트 이후 경과 시간 (초)

## 🏗️ 아키텍처

RDS Exporter는 다음과 같은 주요 컴포넌트로 구성됩니다:

1. **RdsInstanceManager**: AWS RDS API를 사용하여 태그 기반으로 대상 RDS 인스턴스를 조회하고 관리
2. **CloudWatchCollector**: AWS CloudWatch API를 사용하여 RDS 인스턴스의 메트릭 데이터 수집
3. **RdsMetricCollector**: 수집 프로세스를 조정하고 메트릭 데이터를 발행자에게 전달
4. **PrometheusPublisher**: 수집된 메트릭을 Prometheus 형식으로 변환하여 제공
5. **HTTP 서버**: Prometheus와 상태 확인을 위한 엔드포인트 제공

## 📝 로깅

로깅 레벨은 환경 변수 `RUST_LOG`를 사용하여 설정할 수 있습니다:

```bash
# 디버그 수준 로깅 활성화
RUST_LOG=debug ./target/release/rds_exporter

# 특정 모듈에 대해서만 로깅 레벨 지정
RUST_LOG=rds_exporter=info,aws_sdk_cloudwatch=warn cargo run
```

## ⚡ 성능 고려사항

- **메모리 사용량**: 캐싱을 통해 AWS API 호출을 최소화하므로 메모리 사용량이 증가할 수 있습니다.
- **API 호출 빈도**: 수집 간격을 너무 짧게 설정하면 AWS API 제한에 도달할 수 있습니다.
- **CPU 사용량**: 많은 수의 RDS 인스턴스를 모니터링할 경우 CPU 사용량이 증가할 수 있습니다.

## 🔧 문제 해결

### 일반적인 문제

1. **AWS 인증 오류**
   - AWS 자격 증명이 올바르게 설정되었는지 확인
   - IAM 사용자/역할에 필요한 권한이 있는지 확인

2. **메트릭이 표시되지 않음**
   - 대상 태그 설정이 올바른지 확인
   - CloudWatch API에 접근 가능한지 확인
   - 로그 레벨을 debug로 설정하여 상세 정보 확인

3. **높은 지연 시간**
   - 수집 간격을 늘려보기
   - CloudWatch 재시도 설정 조정
   - 메트릭 수를 줄이거나 필요한 메트릭만 수집하도록 코드 수정

### 로그 분석

```bash
# 오류 로그만 필터링
./target/release/rds_exporter 2>&1 | grep ERROR

# 특정 인스턴스 관련 로그 필터링
RUST_LOG=debug ./target/release/rds_exporter 2>&1 | grep "db-instance-id"
```

## 💻 개발 가이드

### 새로운 메트릭 추가

`src/metrics/catalog.rs`의 엔진별 목록에 CloudWatch 메트릭 이름을 추가하면 됩니다. CloudWatch `GetMetricData`는 요청한 메트릭 수만큼 과금되므로 필요한 항목만 추가하세요.

### 새로운 게시자 추가

`MetricPublisher` 트레이트를 구현하는 새 구조체를 만들어 다른 형식(예: InfluxDB, Graphite)으로 메트릭을 내보낼 수 있습니다.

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

## 👥 참여하기

1. 프로젝트를 Fork하기
2. 기능 브랜치 생성 (`git checkout -b feature/amazing-feature`)
3. 변경사항 커밋 (`git commit -m 'Add amazing feature'`)
4. 브랜치에 Push (`git push origin feature/amazing-feature`)
5. Pull Request 열기

## 📄 라이센스

이 프로젝트는 MIT 라이센스 하에 배포됩니다.