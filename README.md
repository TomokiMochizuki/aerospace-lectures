# Aerospace Lectures &amp; Tools

航空宇宙工学の大学講義ノートと、関連する解析ツールを、ブラウザで閲覧しやすい単一 HTML サイトにまとめた個人用アーカイブです。

🌐 **公開サイト:** https://tomokimochizuki.github.io/aerospace-lectures/

> このサイトは個人の学習用にまとめたものです。検索エンジンにはインデックスされない設定にしてあります（URL を知っている人のみアクセスできます）。

---

## 収録している講義

| 講義 | 内容 | リンク |
|------|------|------|
| **航空機力学第二・第三** (Aircraft Flight Dynamics II & III) | 運動方程式・線形化・縦と横の安定微係数・固有運動（短周期、フゴイド、ロール、スパイラル、ダッチロール） | [`flight-dynamics-2-3/`](./flight-dynamics-2-3/) |
| **航空宇宙自動制御 第一・第二** (Aerospace Automatic Control I & II) | 古典制御（ラプラス変換・伝達関数・周波数応答・PID・安定判別）から現代制御（状態空間・可制御性／可観測性・状態フィードバック・オブザーバ・最適レギュレータ） | [`aircraft-control/`](./aircraft-control/) |
| **基礎振動論** (Foundations of Vibration Theory) | 1 自由度の自由・強制・減衰振動から、多自由度系の固有モード・動吸振器・モード解析、自励振動（フラッター）、Mathieu 方程式によるパラメータ励振 | [`vibration-theory/`](./vibration-theory/) |
| **空気力学第一** (Aerodynamics I) | 空気の二大特性（粘性・圧縮性）／連続の式・運動方程式・ベルヌーイの式／レイノルズ数と境界層／層流・乱流の遷移と剝離／等エントロピー関係式・ラバール管・衝撃波 | [`aerodynamics-1/`](./aerodynamics-1/) |
| **空気力学第二** (Aerodynamics II — A & B) | レーリー問題・境界層・低レイノルズ数流れ／Navier–Stokes と保存則／渦・循環・ポテンシャル流／ジュコフスキー翼・揚力線理論・誘導抵抗・差分法によるポテンシャル流の数値解 | [`aerodynamics-2/`](./aerodynamics-2/) |
| **空気力学第三** (Aerodynamics III — 圧縮性流体) | 圧縮性流れ／等エントロピー流・チョーク／垂直/斜め衝撃波・Rankine–Hugoniot／Fanno・Rayleigh／特性曲線・リーマン不変量・衝撃波管／Prandtl–Meyer／ラバルノズル（過/適正/不足膨張） | [`aerodynamics-3/`](./aerodynamics-3/) |
| **宇宙軌道力学** (Spacecraft Orbital Mechanics) | 二体問題・軌道方程式・円錐曲線・軌道要素／$J_2$ 摂動・ヒル方程式／ホーマン遷移・ランベルト問題／惑星間飛行・スイングバイ（VEEGA まで） | [`orbital-mechanics/`](./orbital-mechanics/) |
| **宇宙機制御工学** (Spacecraft Control Engineering) | DCM/Euler/Quaternion → 剛体ダイナミクス → 環境トルク → 姿勢安定化 4 モード → Kalman Filter → Multiplicative EKF (IRU + Star Sensor) を 7 章で一気通貫 | [`spacecraft-control/`](./spacecraft-control/) |
| **宇宙工学演習** (Space Engineering Exercises) | 推進系 5 課題（推進効率・ロケット方程式・ペイロード比・断熱火炎温度・ノズル設計・推力係数・ターボポンプ／エンジンサイクル）＋ 静止通信衛星 1 機を ΔV からロケットサイジングまで通す最終課題 | [`space-engineering-exercises/`](./space-engineering-exercises/) |
| **基礎材料力学** (Foundations of Strength of Materials) | 応力・ひずみ／引張・ねじり・曲げ／Mohr 円と降伏条件／はりのたわみと不静定問題／薄肉・厚肉円管／Euler 座屈／ひずみエネルギー原理・Castigliano の定理 (全 12 章) | [`basic-strength-of-materials/`](./basic-strength-of-materials/) |
| **構造振動論** (Structural Vibration Theory) | 連続体（はり）の振動の近似解法 ── はりの曲げ振動の運動方程式・ハミルトンの原理／レイリー・リッツ法とモード解析／有限要素法（エルミートはり要素）と、波動 ── 縦波の伝播・エネルギ／波の反射・定常波・固有振動数／曲げ波の分散と群速度（$a_g=2a_B$）＋ 数値例 ── リッツ法で解く自由-自由テーパはり（実在翼）の固有振動。FEM 梁シミュレータ・Rayleigh-Ritz 収束・波の反射・波束・テーパはり固有モードのリッツ法ライブ計算・材料界面の応力パルス反射透過のライブデモ付き | [`structural-vibration/`](./structural-vibration/) |
| **航空機構造力学** (Aircraft Structural Mechanics) | 第一（第 0〜6 章）：航空機に作用する荷重（突風・運動荷重、V-n 線図）／機体構造の成り立ち（セミモノコック構造）／薄肉断面はりの理論 ── 曲げ・せん断流・せん断中心・ねじり。第二（第 7〜9 章）：構造強度（Tresca・von Mises・破壊力学・Griffith・疲労・Paris 則）／継手の強度（せん断・引張・接着継手）／複合材料の力学（直交異方性・古典積層理論・ABD 行列）。降伏包絡線・き裂進展・ABD 行列エクスプローラ等 13 図解付き | [`aircraft-structural-mechanics/`](./aircraft-structural-mechanics/) |
| **弾性力学** (Theory of Elasticity) | 応力・ひずみテンソルと構成則の基礎整理／平板の曲げ（Kirchhoff-Love 理論）／大たわみ理論（von Kármán）／座屈理論。Mohr 円と応力テンソル回転の連動などライブデモ付き | [`elasticity/`](./elasticity/) |
| **数値構造解析** (Numerical Structural Analysis) | 有限要素法の概要／境界値問題の強形式・弱形式／ガラーキン法と区分線形近似／ばねの剛性方程式と重ね合わせ／座標変換と 2 次元トラス／連立 1 次方程式の解法（ガウス消去・LU 分解・ガウス＝ザイデル法）／2 次元弾性体の FEM（三角形 1 次要素・形状関数・B マトリックス・要素剛性・等価節点力・アセンブリ・後処理）／発展（アイソパラメトリック要素・非線形・動的 FEM）／Excel FEM 演習と円孔板の応力集中（Kirsch 解、メッシュ収束）。梁のライブ FEM ソルバ・Kirsch 応力ヒートマップなど 13 のライブデモ付き（全 13 章） | [`numerical-structural-analysis/`](./numerical-structural-analysis/) |
| **航空宇宙推進学第二** (Aerospace Propulsion II — 伝熱工学) | 伝熱の三形態（フーリエ／ニュートン冷却則／ステファン・ボルツマン）／熱伝導方程式・等価熱回路・フィン・非定常熱伝導（Bi/Fo 数・集中熱容量）／対流熱伝達（次元解析・Navier–Stokes・円管 Poiseuille と Nu=4.36/3.66・Blasius/Pohlhausen・混合長とアナロジー・Dittus–Boelter／高速気流の回復温度・Fay–Riddell・Bartz／自然対流・ブジネ近似・Churchill–Chu）／沸騰（沸騰曲線・CHF・核沸騰・Rohsenow/Kutateladze/Zuber）／輻射（プランク・ウィーン・キルヒホッフ・形態係数）／熱交換器（向流/並流・LMTD・NTU 法・設計手順）（全 18 章） | [`propulsion-2/`](./propulsion-2/) |

今後、別の航空宇宙関連講義のノートを順次追加予定。

---

## 解析ツール (講義とは別系統)

特定のトピックを比較・整理するための独立資料。多くのページはブラウザ内で動く JS / Canvas のライブデモを併設している。

| ツール | 内容 | リンク |
|--------|------|------|
| **オンライン同定手法 比較整理** | RLS / 忘却 RLS / NIS-triggered VRF / PCA・PLS-RLS / Block-wise RLS / Kernel RLS / Last-layer RLS / 拡張状態 EKF を擬似コード付きで比較 | [`tools/online-identification/`](./tools/online-identification/) |
| **CDH のメモリ管理とメモリアクセス** | 人工衛星 CDH を題材に、メモリ階層・スタック／ヒープ・フェッチデコード実行サイクル・宇宙特有の制約 (SEU/ECC/MPU/静的プール) をアニメーション付きで解説 | [`tools/cdh-memory/`](./tools/cdh-memory/) |
| **姿勢決定アルゴリズム比較 (TRIAD &amp; QUEST)** | Wahba 問題の代表 5 手法 — TRIAD / Davenport q-method / QUEST / Sequential Rotation / SVD (Markley) — を数式・Rust 擬似コード・ブラウザ内 Monte Carlo で比較 | [`tools/triad-quest/`](./tools/triad-quest/) |
| **C2A Core 解説** | 衛星 OBC FSW フレームワーク c2a-core のコア構造（CCP 3 段パイプライン、BCT/BCE、Block Command の 4 展開モード、自己 Deploy ループ／TaskList／モード遷移）をアニメーション付きで | [`tools/c2a-core/`](./tools/c2a-core/) |
| **iLQR / iLQG / DDP / AL-iLQR 家系図** | LQR → iLQR (非線形) → iLQG (ノイズ・feedback gain) → DDP (動力学 2 次展開) → AL-iLQR (拡張ラグランジアン制約) を 1D ロケット降下の Web ソルバ付きで横断 | [`tools/ilq-control/`](./tools/ilq-control/) |
| **UKF / Particle / Cubature 家系図** | EKF の限界から始めて Unscented Transform / Particle Filter / Cubature KF を数式・サンプリング戦略・ブラウザ内 1D 推定デモで比較。「宇宙機制御工学」§6 EKF の続編 | [`tools/state-estimation/`](./tools/state-estimation/) |
| **Sliding Mode と H∞（ロバスト制御）** | モデル不確かさ・持続外乱に構造的に強い 2 古典 — Sliding Mode (Utkin 1977) と H∞ (Doyle/Glover/Khargonekar/Francis 1989) — を 1D 姿勢制御ライブデモで比較 | [`tools/robust-control/`](./tools/robust-control/) |
| **消散性理論（Dissipativity）** | 状態方程式・観測方程式 → Lyapunov 関数 → LMI（Lyapunov 不等式）→ L2 ゲイン → 有界実補題を前提知識として積み上げ、すべてを束ねる消散不等式 $\dot V \le s(w,z)$ へ。相平面・L2 ゲイン・貯蔵タンクの 3 ライブデモ付き | [`tools/dissipativity/`](./tools/dissipativity/) |
| **編隊飛行衛星 (HCW → ROE)** | HCW (Hill 1878 / Clohessy &amp; Wiltshire 1960) を根に、TH/YA・SS/Sabatini (J2)・D'Amico ROE までを Hill frame ライブシミュレーション＋自然編隊プリセット付きで整理 | [`tools/formation-flying/`](./tools/formation-flying/) |
| **CDGNSS（搬送波位相差分相対航法）** | 編隊飛行の主観測 CDGNSS を一気通貫で解説。GNSS 観測方程式（擬似距離・搬送波位相・GRAPHIC）→ Single Difference（衛星時計消去）→ Double Difference（受信機時計消去）→ LAMBDA / MLAMBDA 法（Z 変換無相関化・ILS・縮小楕円体探索・ratio test）。差分ジオメトリ＋誤差バジェット／LAMBDA 探索空間／Float→Fix 逐次推定の 3 ライブデモ付き | [`tools/cdgnss/`](./tools/cdgnss/) |
| **推論 TAG 資料集** | 推論 TAG 用の輪読資料ハブ。章ごとにマスターページ（全体像）を置き、その下に詳しさ違いの版・担当別ページを並べる構成。PRML **第1章**（演習中心の要約版＋通読・図解の詳説版）／**第2章**（図解マスター＋証明つき詳細版・前半／後半）／**第3章**（マスター＋前半詳細版 〜§3.3.2・後半詳細版 §3.3.3 以降）／**第4章**（線形識別モデルの全体像）／**第5章**（ニューラルネットワーク前半 §5.1–5.4・後半 §5.5–5.7、いずれも証明つき・演習解説）を収録し、過学習・正則化・ガウス分布・万能近似などのインタラクティブ JS デモを併設 | [`tools/tag-inference/`](./tools/tag-inference/) |

---

## 特徴

- **完全に自己完結した HTML**：CDN からは Google Fonts と MathJax のみ読み込み。それ以外の画像・ビルド依存は無し。
- **数式は MathJax**：教科書と同じ記法でブラウザ上にレンダリング。
- **クラシカルな組版**：ナビーとクリームを基調とした、論文／教科書に近い読みやすいデザイン。Tools は teal、Inference TAG は purple のアクセントで動線を区別。
- **ライブデモ**：CDH のメモリ動作、TRIAD/QUEST の Monte Carlo、C2A の Block Command 展開、iLQ 系の 1D ロケット降下ソルバ、UKF/PF/CKF の 1D 推定、Sliding Mode/H∞ の姿勢制御、HCW vs 真の 2 体軌道、PRML の多項式過学習／正則化／ガウス分布 など、Canvas/SVG ベースの動くデモを多数併設。
- **キーボード操作対応**：左右矢印キー / PageUp・PageDown でセクション間を移動可能（各講義ページ内）。
- **印刷対応**：ブラウザの「印刷 → PDF として保存」で整った PDF が出力される。

---

## ファイル構成

```
.
├── index.html                            # メインページ（講義一覧＋ツール一覧）
├── README.md
├── .gitignore
│
├── flight-dynamics-2-3/index.html        # 航空機力学第二・第三
├── aircraft-control/
│   ├── index.html                        # 航空宇宙自動制御 第一・第二
│   └── state-space-examples/index.html
├── vibration-theory/index.html           # 基礎振動論
├── aerodynamics-1/index.html             # 空気力学第一
├── aerodynamics-2/
│   ├── index.html                        # 空気力学第二（A & B）
│   ├── Aerodynamics_2B.ipynb             # 参考 Jupyter ノート
│   └── potential-flow/index.html
├── aerodynamics-3/index.html             # 空気力学第三（圧縮性流体）
├── orbital-mechanics/index.html          # 宇宙軌道力学
├── spacecraft-control/index.html         # 宇宙機制御工学
├── space-engineering-exercises/index.html # 宇宙工学演習
├── basic-strength-of-materials/index.html # 基礎材料力学
├── structural-vibration/index.html       # 構造振動論
├── aircraft-structural-mechanics/index.html # 航空機構造力学
├── elasticity/index.html                 # 弾性力学
├── numerical-structural-analysis/index.html # 数値構造解析
├── propulsion-2/index.html               # 航空宇宙推進学第二（伝熱工学）
│
└── tools/
    ├── online-identification/index.html  # オンライン同定手法
    ├── cdh-memory/index.html             # CDH メモリ管理
    ├── triad-quest/
    │   ├── index.html                    # TRIAD & QUEST
    │   └── orts-plugin/                  # Rust 補助プラグイン
    ├── c2a-core/index.html               # C2A Core 解説
    ├── ilq-control/
    │   ├── index.html                    # iLQR / iLQG / DDP / AL-iLQR
    │   └── ddp/index.html
    ├── state-estimation/index.html       # UKF / Particle / Cubature
    ├── robust-control/index.html         # Sliding Mode と H∞
    ├── dissipativity/index.html          # 消散性理論
    ├── formation-flying/index.html       # 編隊飛行衛星
    ├── cdgnss/index.html                 # CDGNSS 相対航法
    └── tag-inference/
        ├── index.html                    # 推論 TAG 入口（章ごとに整理）
        ├── prml-ch1/index.html              # PRML 第1章 要約版（演習中心）
        ├── prml-ch1-okada/index.html        # PRML 第1章 詳説版（通読・図解, okada）
        ├── prml-ch2/index.html              # PRML 第2章 マスター（図解・全節）
        ├── prml-ch2-kake/index.html         # PRML 第2章 詳細版（§2.3.4 まで, kake）
        ├── prml-ch2-ogoshi/index.html       # PRML 第2章 後半（§2.3.5 以降, ogoshi）
        ├── prml-ch3/index.html              # PRML 第3章 マスター（線形回帰のまとめ）
        ├── prml-ch3-hirano/index.html       # PRML 第3章 前半詳細版（〜§3.3.2, hirano）
        ├── prml-ch3-katakura/index.html     # PRML 第3章 後半詳細版（§3.3.3 以降, katakura）
        ├── prml-ch4/index.html              # PRML 第4章 概要（線形識別モデル）
        ├── prml-ch5-mochizuki/index.html    # PRML 第5章 前半（§5.1–5.4, mochizuki）
        └── prml-ch5-moriai/index.html       # PRML 第5章 後半（§5.5–5.7, moriai）
```

新しい講義を追加するときは:
1. ルート直下に新しいフォルダを切り、そこに `index.html` を置く
2. ルートの `index.html` の `lecture-grid` 内に新しい `<a class="lecture-card">…</a>` を追加（または Tools セクションに `tool-card`）

---

## ローカルで見る

```powershell
# Windows: ダブルクリックでもブラウザで開く
start index.html
```

```bash
# 簡易サーバ（推奨。CDN フォントが安定して読み込まれる）
python -m http.server 8000
# → http://localhost:8000 を開く
```

ライブデモ付きのページ（`tools/*` の多く、`tools/tag-inference/` 配下の各章ページ）は、`file://` で開くと一部の挙動が制限される場合があるため、ローカルサーバ経由を推奨。

---

## デプロイ（GitHub Pages）

このリポジトリは GitHub Pages で公開されている。

**Settings → Pages** で以下を設定:
- Source: `Deploy from a branch`
- Branch: `main` / Folder: `/ (root)`

`main` への push が反映されるまでは数分。

---

## 元資料・クレジット

- **航空機力学第二・第三**：土屋 武司 教授（東京大学）講義資料、参考書『航空機力学入門』（東京大学出版会）
- **航空宇宙自動制御 第一・第二**：土屋 武司 教授（東京大学）講義資料
- **基礎振動論**：姫野 武洋 教授（東京大学）講義資料（2020 年度）
- **空気力学第二（A & B）**：鈴木 宏二郎 教授ほか（東京大学 工学部 航空宇宙工学科）講義資料（2020 年度）。参考 FORTRAN プログラムの著作者は K. Suzuki (GSFS, U-Tokyo)
- **空気力学第三（圧縮性流体）**：柳澤 潤一郎 准教授ほか（東京大学 工学部 航空宇宙工学科）講義資料（2020 年度）。参考書：松尾一泰『圧縮性流体力学』（オーム社）、佐宗章弘『圧縮性流体力学・衝撃波』（コロナ社）、Liepmann &amp; Roshko, *Elements of Gas Dynamics*
- **構造振動論**：東京大学 工学部 航空宇宙工学科「構造振動論」（2020 年度）講義資料（手書き講義ノート 第 1 章「連続体の振動の近似解法」・第 2 章「波動」）を底本に要約・再構成。数値例はレポート課題（リッツ法によるテーパはりの固有振動解析）に基づく
- **航空機構造力学**：東京大学 工学部 航空宇宙工学科「航空機構造力学第一」（第 0〜6 章）・「航空機構造力学第二」（第 7〜9 章、いずれも 2020 年度）講義資料を底本に要約・再構成
- **弾性力学**：東京大学 工学部 航空宇宙工学科「弾性力学第二」（2020 年度）講義資料（第 1〜3 章、スキャンノート）を底本に要約・再構成。基礎の整理の章は標準的な弾性力学の内容で補完
- **数値構造解析**：東京大学 工学部 航空宇宙工学科「数値構造解析」（2020 年度、水口 周 講師）講義資料（第 1〜7 回、第 4 回欠番）とレポート課題（梁曲げのメッシュ収束・円孔板の応力集中解析）を底本に要約・再構成。参考書：竹内・樫山・寺田『計算力学（第 2 版）』、吉野・天谷『Excel による有限要素法』ほか
- **航空宇宙推進学第二（伝熱工学）**：寺本 進 教授（東京大学 工学部 航空宇宙工学科）「航空宇宙推進学第二」（2020 年度）講義資料（第 1〜11 回）を底本に要約・再構成
- **宇宙機制御工学**：Kalman (1960)、Lefferts / Markley / Shuster (1982) MEKF を主な参照軸として再構成
- **PRML 第1〜5章ノート**：Christopher M. Bishop, *Pattern Recognition and Machine Learning*, Chapter 1–5 を底本に、輪読用にパラフレーズ・解説したもの。教科書本文の転載ではない
- **解析ツール群**（Online Identification / CDH Memory / TRIAD &amp; QUEST / C2A Core / iLQ Family / State Estimation / Robust Control / Formation Flying / Inference TAG）：個別の論文・教科書への参照は各ページ末尾に明記

本サイトは元の講義資料・参考書の内容を要約・再構成して個人学習用にまとめたものです。著作権は元の講義資料および参考書の著者に帰属します。商用利用や再配布はご遠慮ください。
