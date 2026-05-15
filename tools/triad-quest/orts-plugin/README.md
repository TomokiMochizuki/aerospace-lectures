# triad-quest ORTS plugin

ORTS ([sksat/orts](https://github.com/sksat/orts)) 用の **姿勢決定 (Wahba) プラグイン**
proof-of-concept。軌道上で **Davenport q-method (4×4 K 行列, パッシブ Hamilton 規約)**
を毎 tick で走らせ、ホストから渡る真姿勢と比較した角度誤差を `log()` に流す。

* **目的** : ブラウザツール `tools/triad-quest/index.html` で書いた 7 手法の妥当性を、
  ORTS の本物の軌道伝搬 (J2/n-body/SGP4)・IGRF-14・センサノイズの上で検証する足場を作る。
* **対象アルゴリズム** : 今回は q-method 一本のみ実装。TRIAD / Shuster QUEST /
  QUEST closed / Sequential Rotation / Γ-pivot / SVD は後追いで足す前提。
* **参照ベクトル**
  * 太陽 (ECI) : 自前で Meeus 低精度公式 (誤差 < 0.01°)
  * 磁場 (ECI) : ホストの `magnetic-field-eci(pos, epoch)` をそのまま使用 (IGRF-14)
* **重み付け** : 各センサの 1σ を config で渡し、$w_i = 1/\sigma_i^2$ を適用。

## 前提

* Rust toolchain (stable, 1.75+)
* `wasm32-wasi-preview2` target
* [`cargo-component`](https://github.com/bytecodealliance/cargo-component)
* ORTS 本体 (cargo run できる状態にしておく)

```bash
rustup target add wasm32-wasi-preview2     # 既に入っていれば不要
cargo install cargo-component
```

## ビルド

```bash
cd tools/triad-quest/orts-plugin
cargo component build --release
```

生成物は `target/wasm32-wasi-preview2/release/triad_quest_orts_plugin.wasm`。

## 実行

`orts.toml` 例 (一部) :

```toml
body = "earth"
dt = 1.0
duration = 5400.0   # ≈ LEO 1 周

[[satellites]]
id = "wahba-demo"
sensors = ["sun_sensor", "magnetometer"]

[satellites.orbit]
type = "circular"
altitude = 500       # km

[satellites.attitude]
# 任意の固定姿勢でもいいし、簡易制御プラグインを別途付けてもよい。
type = "lvlh"

[[satellites.plugins]]
path = "tools/triad-quest/orts-plugin/target/wasm32-wasi-preview2/release/triad_quest_orts_plugin.wasm"
config = """
{
  "sample_period": 1.0,
  "sigma_sun_deg": 0.1,
  "sigma_mag_deg": 1.0,
  "record": true
}
"""
```

`record: true` を立てると、毎 tick `REPLAY {...}` 形式の NDJSON 行をホストログに流す。

```bash
orts run --config orts.toml
```

期待されるログ抜粋 :

```
INFO  triad-quest orts-plugin starting: dt=1s sigma_sun=0.1deg sigma_mag=1deg
INFO  t=12345.000s  err=0.9173°  q_est=[0.0021,-0.0117,0.7062,0.7079]
INFO  t=12346.000s  err=0.8421°  q_est=[0.0023,-0.0119,0.7064,0.7078]
...
```

CSV / RRD への記録は ORTS 本体の機能で取れるので、`orts convert` などでオフライン解析へ流せる。

## ブラウザツールへの NDJSON リプレイ

### 一番手早く試す方法：同梱サンプル

ORTS / Rust toolchain を一切セットアップせずに動作確認したい場合は、
`tools/triad-quest/orts-plugin/sample.ndjson`（同梱）をそのまま使える。
ブラウザツールを開いて **「ORTS リプレイ：▸ Try sample」** ボタンを押すと
即時ロードされる（fetch が file:// で塞がれていれば JS 側で同じシナリオを
再生成してフォールバックするので、ローカルサーバ不要）。

サンプルは `generate-sample.ps1` から決定的に再生成できる :

```powershell
pwsh -NoProfile -ExecutionPolicy Bypass -File generate-sample.ps1
```

シナリオは LEO 500 km/51.6° 軌道相当の幾何で、固定軸まわりに 0.5°/s で
緩やかに回転する真姿勢を 180 サンプル (3 分・1 Hz) 出力する。

リプレイ行の **「再生速度」** スライダで ×0.1 〜 ×20 まで早送り / スロー再生
できる（合成モードの角速度 ω スライダとは独立）。

### 実機 ORTS 出力からの NDJSON

`record: true` で走らせたあと、ORTS のログから `REPLAY ` 行だけを抽出して
`recording.ndjson` を作る :

```bash
# ログを stdout に出している場合
orts run --config orts.toml | grep '^REPLAY ' | sed 's/^REPLAY //' > recording.ndjson

# ログを既にファイルに保存している場合
grep '^REPLAY ' orts.log | sed 's/^REPLAY //' > recording.ndjson
```

1 行 1 JSON で、スキーマは次の通り (v=1) :

```json
{"v":1,"t":123.456789,"jd":2460000.000000000,
 "r_sun_eci":[0.41,0.83,0.36],
 "r_mag_eci":[0.12,-0.94,0.31],
 "b_sun_body":[0.42,0.82,0.35],
 "b_mag_body":[0.14,-0.93,0.32],
 "q_truth":[0.01,0.02,0.71,0.71]}
```

`recording.ndjson` ができたら `tools/triad-quest/index.html` を開いて
**「ORTS リプレイ：Load NDJSON」** ボタンから読み込めば、ブラウザ側で 7 手法を
同じ観測ベクトルに対して走らせ直し、3D / カード / 誤差グラフでビジュアル化される。

## コードレイアウト

```
orts-plugin/
├── Cargo.toml            # cargo-component 設定とプラグインパッケージング
├── README.md
├── generate-sample.ps1   # 同梱 sample.ndjson の再生成スクリプト
├── sample.ndjson         # ブラウザツールの「▸ Try sample」が読む既定 NDJSON
└── src/
    └── lib.rs            # Guest 実装 (metadata / current_mode / run)
                          # + q-method + Meeus sun + Wahba helpers
```

主要関数 :

| 関数 | 説明 |
|------|------|
| `Component::run` | tick ループ。センサ受信 → ECI 参照組み立て → q-method → 誤差ログ → noop コマンド送信 |
| `q_method` | $\mathbf{B} \to (\mathbf{S}, \sigma, \mathbf{z})$, $\mathbf{K} = [[\mathbf{S}-\sigma\mathbf{I}, -\mathbf{z}], [-\mathbf{z}^\top, \sigma]]$ (パッシブ Hamilton), 対称 eigendecomp, 最大固有値の固有ベクトル |
| `sun_direction_eci` | Meeus 低精度太陽位置 (true longitude + 黄道傾斜) |
| `ang_error_deg` | $\mathbf{q}_\text{err} = \mathbf{q}_\text{est}\otimes\mathbf{q}_\text{truth}^*$ → $2\arccos\|q_w\|$ |

`#[cfg(test)]` に春分の Sun direction と 30° 回転回復の単体テストあり (`cargo test`)。

## 既知の TODO

* SDK の WIT モジュールパス (`orts_plugin_sdk::bindings::orts::plugin::*`) は
  SDK のリリースバージョン次第で変わる可能性あり。動かなかったら ORTS の
  example (`plugin-sdk/examples/bdot-finite-diff`) の import 構造に合わせて修正する。
* 太陽センサが OFF になる食 (eclipse) 区間は今は単に skip。本来は magnetometer 1 本での縮退 (推定不能) を扱うべき。
* 残り 6 手法 (TRIAD / Shuster QUEST / QUEST closed / SeqRot / Γ-pivot / SVD) は同じ I/O に差し替えるだけなので追加は容易。
* ORTS 側のセンサノイズ設定とプラグイン側 `sigma_*_deg` が一致していること前提。揃わない場合は Wahba 重みが最適でなくなる。
