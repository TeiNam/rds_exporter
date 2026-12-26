<div align="center">

# rds_exporter

**タグを付けるだけで、Amazon RDS・Aurora のメトリクスを Prometheus へ**

[![License](https://img.shields.io/github/license/TeiNam/rds_exporter)](LICENSE)

![Rust](https://img.shields.io/badge/Rust-1.94+-000000?logo=rust&logoColor=white)
![Amazon CloudWatch](https://img.shields.io/badge/Amazon-CloudWatch-FF4F8B)
![Prometheus](https://img.shields.io/badge/Prometheus-E6522C?logo=prometheus&logoColor=white)

[![Buy Me A Coffee](https://img.shields.io/badge/Buy%20Me%20A%20Coffee-FFDD00?style=for-the-badge&logo=buy-me-a-coffee&logoColor=black)](https://buymeacoffee.com/teinam)

[Quick Start](#quick-start) · [IAM と料金](#iam-権限と料金) · [設定](docs/configuration.md) · [メトリクス](docs/metrics.md) · [コントリビュート](#コントリビュート)

[English](README.md) · [한국어](README.ko.md) · **日本語**

<img src="docs/assets/demo.gif" alt="env=prd タグを対象に exporter を起動し、/metrics を curl で読み取って orders-prd と billing-prd の CPU 使用率と接続数を表示する流れ（サンプルデータ）" width="800">

</div>

rds_exporter は、指定したタグが付いた RDS・Aurora インスタンスを見つけて CloudWatch のメトリクスを読み取り、Prometheus 向けに `/metrics` で公開します。
すでに Prometheus を使っていて、インスタンスを一つずつ登録せずにデータベースも同じダッシュボードとアラートで見たいチームのためのツールです。

## 特長

- **新しい DB が自動で加わります。** インスタンスにタグを付けると、5 分ほどで収集が始まります。インスタンスを削除するかタグを外すと、メトリクスも消えます。
- **エンジンごとに必要な項目を収集します。** CPU・メモリ・接続数・I/O などの共通項目に加え、Aurora MySQL、Aurora PostgreSQL、RDS MySQL、MariaDB、PostgreSQL それぞれの一覧があります。
- **エンジンにない項目に料金はかかりません。** CloudWatch はリクエストしたメトリクス数で課金されるため、そのエンジンが提供する項目だけをリクエストします。
- **1 台が失敗しても残りは収集を続けます。** CloudWatch の呼び出しに失敗すると再試行し、それでも失敗したインスタンスだけをその回から除きます。
- **バイナリ一つで動き、DB は不要です。** 設定は YAML ファイルと環境変数で行います。

## Quick Start

Rust 1.94.1 以降と、[下記の権限](#iam-権限と料金)を持つ AWS 認証情報が必要です。プロファイル、リージョン、タグは自分の値に置き換えてください。

```bash
git clone https://github.com/TeiNam/rds_exporter.git
cd rds_exporter
export AWS_PROFILE=your-profile
export APP_AWS__REGION=us-east-1
export APP_TARGET__TAG_KEY=env APP_TARGET__TAG_VALUE=prd
cargo run --release
```

別のターミナルで確認します。

```bash
curl http://localhost:9043/metrics
```

最初の収集が終わると、次のような行が表示されます(値は例です)。

```text
rds_cpuutilization{availability_zone="us-east-1a",class="db.r8g.large",db_instance_identifier="orders-prd",engine="aurora-mysql",engine_version="8.0.mysql_aurora.3.08.0"} 12.5
```

既定は development モードで、`127.0.0.1` だけで待ち受け、`env=dev` タグを探します。サーバーでは `RUN_MODE=production` を指定してください。すべての設定と Dockerfile は[設定ドキュメント](docs/configuration.md)(韓国語)にあります。

続いて Prometheus に追加します。

```yaml
scrape_configs:
  - job_name: rds
    scrape_interval: 60s
    static_configs:
      - targets: ["localhost:9043"]
```

## IAM 権限と料金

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
> `GetMetricData` は有料の API です。1,000 メトリクスあたり $0.01(us-east-1・ap-northeast-2、2026 年 12 月時点)なので、60 秒ごとに 22〜32 個を収集すると、1 インスタンスあたり月に約 $9.50〜$13.80 かかります。`APP_EXPORTER__COLLECTION_INTERVAL` を長くすると下がります。

## 動作の流れ

<img src="docs/assets/workflow.ja.svg" alt="RDS インスタンスにタグを付ける。exporter がタグの一致するインスタンスを探し、5 分ごとに再確認する。エンジンに合ったメトリクスの最新値を CloudWatch から読み取って /metrics を更新し、60 秒ごとに繰り返す。Prometheus がスクレイプして保存し、Grafana がダッシュボードと通知で見せる。" width="800">

タグのないインスタンスは無視します。`/metrics` は最後に収集した値を返すため、スクレイプの頻度を上げても AWS の呼び出しは増えません。Prometheus と Grafana は自分で用意する必要があり、ダッシュボードは付属していません。

## ドキュメント

詳しいドキュメントは韓国語です。

- [設定と運用](docs/configuration.md): 設定項目、AWS 認証、Docker、ログ、トラブルシューティング
- [メトリクス](docs/metrics.md): エンジン別の全 45 項目、単位、ラベル
- [開発](docs/development.md): コード構成、メトリクスやパブリッシャーの追加

## コントリビュート

Issue と Pull Request を歓迎します。先に[開発ドキュメント](docs/development.md)(韓国語)をご覧ください。

## ライセンス

[MIT](LICENSE)
