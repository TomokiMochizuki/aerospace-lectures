# Aerospace Lectures &amp; Tools

航空宇宙工学の大学講義ノートと、関連する解析ツールを、ブラウザで閲覧しやすい単一 HTML サイトにまとめた個人用アーカイブです。

🌐 **公開サイト:** https://tomokimochizuki.github.io/aerospace-lectures/

> このサイトは個人の学習用にまとめたものです。検索エンジンにはインデックスされない設定にしてあります（URL を知っている人のみアクセスできます）。

---

## 収録している講義

| 講義 | 内容 | リンク |
|------|------|------|
| **航空機力学第二・第三** (Aircraft Flight Dynamics II & III) | 運動方程式・線形化・縦と横の安定微係数・固有運動（短周期、フゴイド、ロール、スパイラル、ダッチロール） | [`flight-dynamics-2-3/`](./flight-dynamics-2-3/) |
| **航空宇宙自動制御 第一・第二** (Aerospace Automatic Control I & II) | 古典制御（ラプラス変換・伝達関数・周波数応答・PID・安定判別）から現代制御（状態空間・可制御性／可観測性・状態フィードバック・オブザーバ・最適レギュレータ）まで | [`aircraft-control/`](./aircraft-control/) |
| **基礎振動論** (Foundations of Vibration Theory) | 1 自由度の自由・強制・減衰振動から、多自由度系の固有振動モード・動吸振器・モード解析、自励振動（フラッター）、Mathieu 方程式によるパラメータ励振まで | [`vibration-theory/`](./vibration-theory/) |
| **空気力学第二** (Aerodynamics II — A & B) | レーリー問題・粘性のミクロな見方・境界層・渦核・低レイノルズ数流れ／Navier–Stokes 方程式と保存則／渦・循環・ポテンシャル流れと諸定理（Crocco・Helmholtz・Kutta–Joukowski）／ジュコフスキー翼・揚力線理論・誘導抵抗・差分法によるポテンシャル流の数値解 | [`aerodynamics-2/`](./aerodynamics-2/) |
| **空気力学第三** (Aerodynamics III — 圧縮性流体) | 圧縮性流体の基礎と保存則／等エントロピー流・チョーク・断面積–速度関係／垂直衝撃波・Prandtl の式・Rankine–Hugoniot／Fanno・Rayleigh 流れ／音波・特性曲線とリーマン不変量・有限振幅波・衝撃波管／速度ポテンシャル方程式・Prandtl–Meyer・斜め衝撃波と反射・交差／ラバルノズル（過/適正/不足膨張）と全圧 | [`aerodynamics-3/`](./aerodynamics-3/) |

今後、別の航空宇宙関連講義のノートを順次追加予定。

---

## 解析ツール (講義とは別系統)

特定のトピックを比較・整理するための独立資料。トップページからは「Tools」セクションに分けて動線を区別している。

| ツール | 内容 | リンク |
|--------|------|------|
| **オンライン同定手法 比較整理** (Online Identification Methods Compared) | RLS / 忘却 RLS / NIS-triggered VRF / PCA・PLS-RLS / Block-wise RLS / Kernel RLS / Last-layer RLS / 拡張状態 EKF を擬似コード付きで比較 | [`tools/online-identification/`](./tools/online-identification/) |

---

## 特徴

- **完全に自己完結した HTML**：CDN からは Google Fonts と MathJax のみ読み込み。それ以外の画像・依存ファイルは無し。
- **数式は MathJax**：教科書と同じ記法でブラウザ上にレンダリング。
- **クラシカルな組版**：ナビーとクリームを基調とした、論文/教科書に近い読みやすいデザイン。
- **キーボード操作対応**：左右矢印キー / PageUp・PageDown でセクション間を移動可能（各講義ページ内）。
- **印刷対応**：ブラウザの「印刷 → PDF として保存」で整った PDF が出力される。

---

## ファイル構成

```
.
├── index.html                  # メインページ（講義一覧）
├── README.md
├── .gitignore
├── flight-dynamics-2-3/
│   └── index.html              # 航空機力学第二・第三
├── aircraft-control/
│   └── index.html              # 航空宇宙自動制御 第一・第二
├── vibration-theory/
│   └── index.html              # 基礎振動論
├── aerodynamics-2/
│   └── index.html              # 空気力学第二（A & B）
├── aerodynamics-3/
│   └── index.html              # 空気力学第三（圧縮性流体）
└── tools/
    └── online-identification/
        └── index.html          # オンライン同定手法 比較整理
```

新しい講義を追加するときは:
1. ルート直下に新しいフォルダを切り、そこに `index.html` を置く
2. ルートの `index.html` の `lecture-grid` 内に新しい `<a class="lecture-card">…</a>` を追加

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
- **空気力学第三（圧縮性流体）**：柳澤 潤一郎 准教授ほか（東京大学 工学部 航空宇宙工学科）講義資料（2020 年度）。参考書：松尾一泰『圧縮性流体力学』（オーム社）、佐宗章弘『圧縮性流体力学・衝撃波』（コロナ社）、Liepmann & Roshko, *Elements of Gas Dynamics*

本サイトは元の講義資料の内容を要約・再構成して個人学習用にまとめたものです。著作権は元の講義資料および参考書の著者に帰属します。商用利用や再配布はご遠慮ください。
