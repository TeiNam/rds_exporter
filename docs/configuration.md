# 설정과 운영

[README](../README.ko.md) · [수집 지표](metrics.md) · [개발](development.md)

## 설정을 읽는 순서

뒤에 오는 것이 앞의 값을 덮어쓴다.

1. `config/default.yaml` (필수)
2. `config/<RUN_MODE>.yaml` (없으면 건너뛴다. `RUN_MODE` 기본값은 `development`)
3. `APP_` 로 시작하는 환경 변수

설정 파일은 **실행한 작업 디렉터리의 `config/`** 에서 찾는다. 다른 곳에서 실행하면
`configuration file "config/default" not found` 로 끝난다. 명령줄 옵션은 없다. `--help` 를 붙여도 서버가 그대로 시작된다.

## 설정 파일

```yaml
aws:
  region: ap-northeast-2
  credentials:
    profile: your-sso-profile  # 선택. 없으면 AWS 기본 자격 증명 체인(AWS_PROFILE, IAM Role 등)을 쓴다

exporter:
  host: "0.0.0.0"
  port: 9043
  collection_interval: 60  # 초

target:
  tag_key: "env"
  tag_value: "prd"

cloudwatch:
  period: 60  # 초
  stat: "Average"
  retry_attempts: 3
  retry_delay: 1  # 초
```

## 환경 변수

중첩된 키는 밑줄 두 개(`__`)로 구분한다. 예: `exporter.port` → `APP_EXPORTER__PORT`

`RUN_MODE` 에 따라 기본값이 다르다. 굵게 표시한 값이 서로 다른 항목이다.

| 환경 변수 | 설명 | development (기본) | production |
|---|---|---|---|
| `APP_AWS__REGION` | AWS 리전 | ap-northeast-2 | ap-northeast-2 |
| `APP_AWS__CREDENTIALS__PROFILE` | 고정할 AWS 프로필 | - | - |
| `APP_EXPORTER__HOST` | 메트릭 서버가 바인드할 IP | **127.0.0.1** | **0.0.0.0** |
| `APP_EXPORTER__PORT` | 메트릭 서버 포트 | 9043 | 9043 |
| `APP_EXPORTER__COLLECTION_INTERVAL` | 한 번 수집한 뒤 다음 수집까지 쉬는 시간(초) | 60 | 60 |
| `APP_TARGET__TAG_KEY` | 대상 인스턴스의 태그 키 | env | env |
| `APP_TARGET__TAG_VALUE` | 대상 인스턴스의 태그 값 | **dev** | **prd** |
| `APP_CLOUDWATCH__PERIOD` | CloudWatch 집계 기간(초) | 60 | 60 |
| `APP_CLOUDWATCH__STAT` | CloudWatch 통계(Average, Sum 등). 모든 지표에 같이 적용된다 | Average | Average |
| `APP_CLOUDWATCH__RETRY_ATTEMPTS` | 최대 시도 횟수 | **3** | **5** |
| `APP_CLOUDWATCH__RETRY_DELAY` | 재시도 간격(초) | **1** | **2** |

- 태그 키와 값은 영문 대소문자를 구분하지 않는다.
- 리전은 항상 설정에서 읽는다. `AWS_REGION` 이나 `~/.aws/config` 의 `region` 은 쓰이지 않으므로 `APP_AWS__REGION` 으로 지정한다.
- 한 프로세스는 리전 하나, 태그 하나만 본다. 리전이 여러 개면 리전마다 하나씩 띄운다.

## AWS 인증

`credentials.profile` 을 지정하지 않으면 AWS SDK 의 기본 자격 증명 체인을 따른다.

| 환경 | 방법 |
|---|---|
| 로컬, 프로필 | `AWS_PROFILE=your-profile cargo run --release` |
| 로컬, SSO | `aws sso login --profile your-profile` 후 위와 같이 실행 |
| 로컬, 액세스 키 | `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY` 환경 변수 |
| ECS / EKS | Task / Pod 에 IAM Role 할당 |
| EC2 | 인스턴스에 IAM Role 할당 |
| 온프레미스 | IAM User 자격 증명 |

필요한 권한은 [README](../README.ko.md#iam-권한과-비용)에 있다.

## 운영 환경에서 실행

```bash
cargo build --release
RUN_MODE=production ./target/release/rds_exporter
```

`/metrics` 와 `/health` 에는 인증이 없고 production 모드는 모든 인터페이스에서 받는다. 방화벽이나 보안 그룹으로 Prometheus 만 접근하게 막는다.

### Docker

배포된 이미지는 없다. 저장소 최상위에 아래 `Dockerfile` 을 만들어 직접 빌드한다.

```dockerfile
FROM rust:1-slim-trixie AS builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:trixie-slim
# AWS HTTPS 호출에 루트 인증서가 필요하다
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
# 설정 파일은 작업 디렉터리 기준 config/ 에서 읽는다
WORKDIR /etc/rds_exporter
ENV RUN_MODE=production
COPY --from=builder /app/target/release/rds_exporter /usr/local/bin/
COPY --from=builder /app/config /etc/rds_exporter/config
EXPOSE 9043
CMD ["rds_exporter"]
```

## 엔드포인트

| 경로 | 내용 |
|---|---|
| `/metrics` | Prometheus 텍스트 형식의 최신 지표. 첫 수집이 끝나기 전에는 비어 있다 |
| `/health` | HTTP 서버가 떠 있으면 `200 OK`. AWS 호출이 성공하는지는 알려 주지 않는다 |

## 실패했을 때의 동작

- **인스턴스 목록 조회 실패**: 세 번 시도한 뒤 그 주기를 건너뛴다. `/metrics` 에는 **이전 값이 그대로 남는다.**
- **한 인스턴스의 지표 조회 실패**: 그 인스턴스만 이번 주기의 결과에서 빠진다.
- **CloudWatch 응답이 30초를 넘음**: 재시도하지 않고 그 인스턴스를 건너뛴다.
- **인스턴스 추가·삭제·태그 변경**: 대상 목록을 5분 동안 캐시하므로 반영까지 5분쯤 걸린다.

## 로그

`RUST_LOG` 로 레벨을 정한다. 기본값은 `info` 다.

```bash
RUST_LOG=debug ./target/release/rds_exporter
RUST_LOG=rds_exporter=info,aws_sdk_cloudwatch=warn ./target/release/rds_exporter

# 오류만 보기
./target/release/rds_exporter 2>&1 | grep ERROR
```

시작할 때 적용된 설정 전체를 로그에 남기므로 리전과 태그가 맞는지 먼저 확인할 수 있다.

## 문제 해결

| 증상 | 확인할 것 |
|---|---|
| `CredentialsNotLoaded` | AWS 자격 증명이 설정됐는지, SSO 세션이 만료되지 않았는지 |
| `/metrics` 가 비어 있음 | 시작 로그의 리전과 태그, 인스턴스에 달린 태그, IAM 권한. `RUST_LOG=debug` 로 대상 인스턴스 수를 볼 수 있다 |
| 일부 지표만 없음 | 인스턴스가 제공하지 않는 항목일 수 있다. [수집 지표](metrics.md)의 조건을 확인한다 |
| 다른 서버에서 접속이 안 됨 | development 모드는 `127.0.0.1` 에만 바인드한다. `RUN_MODE=production` 또는 `APP_EXPORTER__HOST=0.0.0.0` |
| API 제한(throttling)이나 비용이 큼 | `APP_EXPORTER__COLLECTION_INTERVAL` 을 늘리거나 [지표 목록](development.md#지표-추가와-제거)을 줄인다 |
