# Buriki-Actor（ブリキアクター）

> ASMR特化の台本作成デスクトップアプリケーション

**Buriki-Actor** は、ASMR音声作品の台本制作に特化したデスクトップアプリケーションです。Rust + Dioxus 0.7で構築され、直感的なGUIで台本の執筆、編集、管理を行えます。将来的には舞台や戯曲などにも対応予定です。

![Version](https://img.shields.io/badge/version-0.0.0-blue)
![Rust](https://img.shields.io/badge/rust-2024-orange)
![Dioxus](https://img.shields.io/badge/dioxus-0.7.3-brightgreen)

このREADME.mdはGitHub Copilotによって書かれました。

## 特徴

### ✨ 主要機能

- 📝 **リッチな台本エディタ**: 台詞、ナレーション、ト書き、BGM、効果音を統合管理
- 👥 **キャラクター管理**: 登場人物と役者の情報を一元管理
- 📚 **チャプター機能**: シーン/チャプターごとにストーリーを整理
- ↩️ **Undo/Redo**: 完全な編集履歴管理（Ctrl+Z / Ctrl+Y）
- 🎨 **カスタマイズ可能なテーマ**: ライト/ダークテーマに対応
- ⌨️ **キーボードショートカット**: 効率的な執筆をサポート
- 💾 **Markdown形式の保存**: 可読性の高いフォーマット
- 📄 **PDF出力**: 台本をPDF形式でエクスポート（実装予定）

### 🎯 ASMR特化機能

- 🎵 **音源管理**: BGMや効果音のファイルパスを台本内で管理
- 🔊 **音源再生**: 音源ファイルの再生機能（実装予定）
- 📊 **タブベース入力**: 入力タイプをタブで切り替え可能

## 技術スタック

- **言語**: Rust (Edition 2024)
- **GUIフレームワーク**: [Dioxus 0.7](https://dioxuslabs.com)
- **状態管理**: Signal-based Reactivity
- **ルーティング**: Dioxus Router
- **スタイリング**: TailwindCSS 4.2 + カスタムCSS
- **Undo/Redo**: `undo` クレート
- **コアロジック**: buriki-system（独自ライブラリ）

## プロジェクト構造

```
buriki-actor/
├── src/
│   ├── main.rs                 # アプリケーションエントリーポイント
│   ├── gui.rs                  # GUIルーティング定義
│   ├── gui/                    # GUI層
│   │   ├── main.rs            # メイン画面
│   │   ├── config.rs          # 設定画面
│   │   ├── debug.rs           # デバッグ画面
│   │   ├── menubar.rs         # メニューバー
│   │   ├── main/              # メイン画面コンポーネント
│   │   │   ├── leftside.rs   # サイドバー
│   │   │   ├── mainside.rs   # 台本表示・入力エリア
│   │   │   ├── component_editdialog.rs  # 編集ダイアログ
│   │   │   ├── component_scriptline.rs  # スクリプトライン表示
│   │   │   └── component_tab.rs         # タブコンポーネント
│   │   └── config/            # 設定画面コンポーネント
│   │       ├── config_theme.rs     # テーマ設定
│   │       ├── config_tab.rs       # タブ表示設定
│   │       ├── config_view.rs      # 表示設定
│   │       └── config_writing.rs   # 執筆設定
│   ├── model/                 # アプリケーションモデル
│   │   ├── applicationstate.rs  # アプリケーション状態
│   │   └── mod.rs
│   └── buriki-system/         # コアライブラリ（サブプロジェクト）
│       ├── src/
│       │   ├── model/         # データモデル
│       │   │   ├── projectstate.rs  # プロジェクト状態
│       │   │   ├── scenario.rs      # シナリオ情報
│       │   │   ├── character.rs     # キャラクター
│       │   │   ├── chapter.rs       # チャプター
│       │   │   ├── line.rs          # スクリプトライン
│       │   │   └── config.rs        # 設定
│       │   ├── core/          # コアロジック
│       │   │   ├── project_save.rs     # 保存機能
│       │   │   ├── project_load.rs     # 読み込み機能
│       │   │   └── project_export.rs   # PDF出力
│       │   └── tests/         # テスト
│       └── README.md          # buriki-systemドキュメント
├── assets/                    # 静的アセット
│   ├── css/
│   │   ├── main.css          # メインスタイル
│   │   └── colorscheme.css   # カラーテーマ定義
│   └── tailwind.css          # TailwindCSSビルド出力
├── Document/                  # ドキュメント
│   ├── MainDOCUMENTATION.md
│   ├── THEME_SYSTEM.md
│   └── Figma/                # UIデザインリファレンス
├── Cargo.toml                # Rust依存関係
├── Dioxus.toml              # Dioxus設定
├── package.json             # Node.js依存関係（Tailwind）
└── README.md                # 基本的なREADME
```

## セットアップ

### 必要要件

- Rust 1.70+ (Edition 2024対応)
- Node.js 16+ (TailwindCSSのため)
- Dioxus CLI

### インストール

1. **リポジトリのクローン**
```bash
git clone <repository-url>
cd Buriki-Actor
```

1. **依存関係のインストール**
```bash
# Rust依存関係
cargo build

# TailwindCSS依存関係
npm install
```

### ビルドとアプリケーション起動

#### 開発モード

```bash
# TailwindCSSのウォッチモード（別ターミナル）
npm run dev

# Dioxusアプリケーションの起動
dx serve --platform desktop
```

または

```bash
cargo run --features desktop
```

#### プロダクションビルド

```bash
# TailwindCSSのビルド
npm run build

# Dioxusアプリケーションのビルド
dx build --release --platform desktop
```

## 使い方

### キーボードショートカット

#### 基本操作
- `Ctrl + N` - 新規プロジェクト作成
- `Ctrl + O` - プロジェクトを開く
- `Ctrl + S` - 保存
- `Ctrl + Shift + S` - 名前を付けて保存
- `Ctrl + Z` - 元に戻す
- `Ctrl + Y` - やり直し

#### 画面操作
- `Ctrl + .` - 設定画面の切り替え
- `Alt + S` - サイドバーの表示/非表示
- `Ctrl + L` - カーソルを行入力欄に移動（実装予定）

#### タブ切り替え
- `Ctrl + 1` - 台詞タブ
- `Ctrl + 2` - ナレーションタブ
- `Ctrl + 3` - ト書きタブ
- `Ctrl + 4` - BGMタブ
- `Ctrl + 5` - 効果音タブ

#### デバッグ機能（デバッグモード時）
- `Ctrl + D` - テーマの切り替え（ライト/ダーク）

### 台本の作成

1. **プロジェクトの初期化**: アプリケーションを起動すると自動的にサンプルプロジェクトが読み込まれます
2. **キャラクターの追加**: サイドバーからキャラクター情報を管理
3. **チャプターの作成**: チャプターを追加してストーリーを構造化
4. **台詞の入力**: タブで入力タイプを選択し、台本を記述
5. **保存**: Ctrl+Sで保存（実装予定）

### データ構造

#### スクリプトラインの種類

- **Dialogue（台詞）**: キャラクターの台詞
- **Narration（ナレーション）**: ナレーター音声
- **StageDirection（ト書き）**: 演出指示
- **BGM（音楽）**: バックグラウンドミュージック
- **SE（効果音）**: サウンドエフェクト
- **Chapter（章）**: チャプター/シーン区切り

## Buriki-Systemライブラリ

Buriki-Actorのコアロジックは独立したライブラリ `buriki-system` として実装されています。

### 主な機能

- 台本データの構造化管理
- Markdown形式のシリアライゼーション/デシリアライゼーション
- PDF出力機能
- バージョン管理されたファイルフォーマット  w
- Undo/Redo用の編集操作定義

詳細は [src/buriki-system/README.md](src/buriki-system/README.md) を参照してください。

### 使用例

```rust
use buriki_system::model::ProjectState;
use buriki_system::core::{save, load, export};

// プロジェクトの作成
let mut project = ProjectState::new();

// データの保存
save(&project.data, "my_scenario.md")?;

// データの読み込み
let loaded = load("my_scenario.md")?;

// PDFエクスポート
export(&project.data, "my_scenario.pdf")?;
```

## 設定

### カラーテーマ

アプリケーションは複数のカラーテーマをサポートしています：

- **White（ライト）**: 明るい背景
- **Black（ダーク）**: 暗い背景

テーマはCSSカスタムプロパティ（CSS Variables）で定義されており、[assets/css/colorscheme.css](assets/css/colorscheme.css) で管理されています。

詳細は [README-THEME.md](README-THEME.md) および [Document/THEME_SYSTEM.md](Document/THEME_SYSTEM.md) を参照してください。

### タブ表示設定

設定画面から各スクリプトラインタイプのタブ表示を切り替えられます：

- 台詞タブ
- ナレーションタブ
- ト書きタブ
- BGMタブ
- 効果音タブ

### 執筆設定

- タブの表示制御
- デバッグモードの有効化

## 開発状況

### ✅ 実装済み

- [x] カラーテーマシステム
- [x] Undo/Redo機能
- [x] キャラクター管理
- [x] チャプター管理
- [x] スクリプトライン編集
- [x] サイドバー情報表示
- [x] 設定画面
- [x] キーボードショートカット
- [x] タブベース入力システム
- [x] データの保存機能
- [x] データの読み込み機能
- [x] ドラッグ&ドロップによる行の並び替え

### 🚧 実装予定

- [ ] PDF出力
- [ ] フォント変更
- [ ] 音源ファイルの再生
- [ ] 縦書き表示
- [ ] ファイルブラウザ統合

### 📋 TODO

- サイドバー幅の調整機能
- より詳細な執筆設定オプション

### 🐛 既知の問題

- **Dioxusのバグ**: input要素でのIME重複入力問題

## ライセンス

このプロジェクトは2つの異なるライセンスで構成されています：

- **Buriki-Actor（GUIアプリケーション）**: MIT License
  - UIコンポーネント、アプリケーションロジック

- **buriki-system（コアライブラリ）**: 独自ライセンス
  - クレジット表示必須
  - 非営利利用のみ
  - 詳細は [src/buriki-system/LICENSE](src/buriki-system/LICENSE) を参照

## 貢献

バグ報告、機能提案、プルリクエストを歓迎します。

### 開発ガイドライン

1. コードスタイルは `rustfmt` に従ってください
2. 新機能には適切なテストを追加してください
3. コミットメッセージは明確に記述してください

## 関連ドキュメント

- [README-Dioxus.md](README-Dioxus.md) - Dioxus 0.7の使用ガイド
- [README-THEME.md](README-THEME.md) - テーマシステムの実装詳細
- [仕様書.md](仕様書.md) - 変数命名規則
- [Document/MainDOCUMENTATION.md](Document/MainDOCUMENTATION.md) - メインドキュメント
- [Document/THEME_SYSTEM.md](Document/THEME_SYSTEM.md) - テーマシステム詳細

## 開発者

- **作者**: ikata

## バージョン履歴

- **v0.0.0** (開発中)
  - 初期開発版
  - 基本的な台本編集機能
  - テーマシステム実装
  - Undo/Redo機能実装

---

**Buriki-Actor** - ASMR台本制作をもっと楽しく、もっと効率的に
