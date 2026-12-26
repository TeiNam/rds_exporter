# 수집 지표

[README](../README.ko.md) · [설정과 운영](configuration.md) · [개발](development.md)

모든 지표는 gauge 이고, 최근 10분 안에 CloudWatch 가 돌려준 값 중 가장 최신 값이다. 엔진이 제공하는 항목만 요청하며, 해당 인스턴스에 값이 없는 지표는 출력하지 않는다. 목록의 원본은 [`src/metrics/catalog.rs`](../src/metrics/catalog.rs) 다.

## 엔진별 요청 수

CloudWatch `GetMetricData` 는 요청한 지표 수만큼 과금된다. 수집할 때마다 인스턴스 하나당 아래 개수를 요청한다.

| 엔진 | 지표 수 | 묶음 |
|---|---|---|
| Aurora MySQL | 32 | 공통 + Aurora 공통 + Aurora MySQL |
| Aurora PostgreSQL | 25 | 공통 + Aurora 공통 + Aurora PostgreSQL |
| RDS PostgreSQL | 28 | 공통 + RDS 공통 + RDS PostgreSQL |
| RDS MySQL | 24 | 공통 + RDS 공통 + RDS MySQL |
| RDS MariaDB | 23 | 공통 + RDS 공통 + `rds_binlogdiskusage` |
| 그 밖(Oracle, SQL Server 등) | 22 | 공통 + RDS 공통 |

인스턴스 단위 지표만 읽는다. Aurora 클러스터 단위 지표(예: `VolumeBytesUsed`)는 수집하지 않는다.

## 레이블

모든 지표에 같은 레이블이 붙는다. 값이 없으면 빈 문자열이다.

| 레이블 | 내용 |
|---|---|
| `db_instance_identifier` | 인스턴스 식별자 |
| `engine` | 엔진(`aurora-mysql`, `postgres` 등) |
| `engine_version` | 엔진 버전 |
| `class` | 인스턴스 클래스 |
| `availability_zone` | 가용 영역 |

이름은 CloudWatch 지표 이름을 소문자로 바꾸고 `rds_` 를 붙인 것이다. `%` 는 `_percent` 가 된다.

## 공통 지표

| 지표 | 내용 |
|---|---|
| `rds_cpuutilization` | CPU 사용률 (%) |
| `rds_cpucreditbalance` | 남은 CPU 크레딧 (t 계열만) |
| `rds_freeablememory` | 사용 가능한 메모리 (바이트) |
| `rds_swapusage` | 스왑 사용량 (바이트) |
| `rds_databaseconnections` | 데이터베이스 연결 수 |
| `rds_readiops`<br>`rds_writeiops` | 초당 읽기/쓰기 I/O 작업 수 |
| `rds_readlatency`<br>`rds_writelatency` | 읽기/쓰기 지연 시간 (초) |
| `rds_readthroughput`<br>`rds_writethroughput` | 읽기/쓰기 처리량 (바이트/초) |
| `rds_diskqueuedepth` | 디스크 대기열 깊이 |
| `rds_networkreceivethroughput`<br>`rds_networktransmitthroughput` | 수신/송신 네트워크 처리량 (바이트/초) |
| `rds_dbload`<br>`rds_dbloadcpu`<br>`rds_dbloadnoncpu` | DB 부하 (평균 활성 세션 수, Performance Insights 필요) |

## Aurora 공통

| 지표 | 내용 |
|---|---|
| `rds_freelocalstorage` | 사용 가능한 로컬 스토리지 (바이트) |
| `rds_buffercachehitratio` | 버퍼 캐시 히트율 (%) |
| `rds_deadlocks` | 초당 데드락 수 |
| `rds_commitlatency` | 커밋 지연 시간 (밀리초) |
| `rds_committhroughput` | 초당 커밋 수 |
| `rds_aurorareplicalag` | 복제 지연 시간 (밀리초, 복제본만) |

## Aurora MySQL

| 지표 | 내용 |
|---|---|
| `rds_queries` | 초당 쿼리 수 |
| `rds_activetransactions` | 초당 활성 트랜잭션 수 (3.08 미만은 `innodb_monitor_enable='all'` 필요) |
| `rds_blockedtransactions` | 초당 차단된 트랜잭션 수 |
| `rds_selectlatency`<br>`rds_dmllatency` | SELECT/DML 지연 시간 (밀리초) |
| `rds_rowlocktime` | 행 잠금 획득에 걸린 시간 (밀리초) |
| `rds_rollbacksegmenthistorylistlength` | 정리되지 않은 undo 로그 수 |
| `rds_auroramemoryhealthstate` | 메모리 상태 (0 정상, 5 보통 압박, 10 심각, 3.06.1 이상) |
| `rds_loginfailures` | 초당 로그인 실패 수 |

## Aurora PostgreSQL

| 지표 | 내용 |
|---|---|
| `rds_maximumusedtransactionids` | 가장 오래된 미정리 트랜잭션 ID의 나이 (약 21억에 도달하면 쓰기 중단) |
| `rds_oldestreplicationslotlag` | 가장 뒤처진 복제 슬롯의 지연 (바이트) |

## RDS 공통 (Aurora 제외)

| 지표 | 내용 |
|---|---|
| `rds_freestoragespace` | 사용 가능한 스토리지 공간 (바이트) |
| `rds_burstbalance` | gp2 버스트 크레딧 잔량 (%) |
| `rds_ebsiobalance_percent`<br>`rds_ebsbytebalance_percent` | EBS I/O·처리량 크레딧 잔량 (%) |
| `rds_replicalag` | 읽기 복제본 지연 시간 (초) |

## RDS MySQL / MariaDB

| 지표 | 내용 |
|---|---|
| `rds_binlogdiskusage` | 바이너리 로그 용량 (바이트) |
| `rds_connectionattempts` | 접속 시도 수 (MySQL만) |

## RDS PostgreSQL

| 지표 | 내용 |
|---|---|
| `rds_maximumusedtransactionids` | 사용된 최대 트랜잭션 ID |
| `rds_oldestreplicationslotlag` | 가장 뒤처진 복제 슬롯의 지연 (바이트) |
| `rds_replicationslotdiskusage` | 복제 슬롯 파일 용량 (바이트) |
| `rds_transactionlogsdiskusage` | 트랜잭션 로그 용량 (바이트) |
| `rds_transactionlogsgeneration` | 초당 트랜잭션 로그 생성량 (바이트/초) |
| `rds_checkpointlag` | 마지막 체크포인트 이후 경과 시간 (초) |
