# Buriki-System

> 台本（シナリオ）管理システムのコアライブラリ

**Buriki-System** は、演劇、映画、ゲームなどの台本を管理するためのRustライブラリです。台詞、キャラクター、チャプター、BGM、効果音などの要素を構造化して管理し、Markdown形式での保存・読み込みやPDFエクスポート機能を提供します。

このREADME.mdはGitHub Copilotによって書かれました。

## 特徴

- 📝 **構造化された台本管理**: キャラクター、チャプター、台詞、ナレーション、ト書きなどを型安全に管理
- 💾 **Markdown形式のシリアライゼーション**: 可読性の高いMarkdown形式で台本を保存・読み込み
- 📄 **PDF出力**: 台本をPDF形式でエクスポート
- ↩️ **Undo/Redo機能**: 編集履歴の管理をサポート
- 🎭 **豊富なスクリプト要素**: 台詞、ナレーション、ト書き、BGM、効果音、チャプターに対応
- 🔍 **バージョン管理**: ファイルフォーマットのバージョン管理をサポート

## 依存関係

```toml
[dependencies]
buriki-system = "0.0.1"
```

### 使用ライブラリ
- `anyhow`: エラーハンドリング
- `rand`: ランダム生成
- `undo`: Undo/Redo機能
- `uuid`: 一意識別子生成
- `cairo-rs`, `pango`, `pangocairo`: PDF出力

## クイックスタート

### プロジェクトの作成

```rust
use buriki_system::model::ProjectState;

// 新しいプロジェクトを作成
let mut project = ProjectState::new();

// シナリオの基本情報を設定
project.data.scenario.title = "私の台本".to_string();
project.data.scenario.author = "作者名".to_string();
project.data.scenario.simple_description = "簡単な説明".to_string();
```

### キャラクターの追加

```rust
use buriki_system::model::Character;

// キャラクターを追加
project.data.characters.add_character("主人公");
project.data.characters.add_character("ヒロイン");

// キャラクター情報を設定
if let Some(character) = project.data.characters.characters.get_mut(0) {
    character.actor = "声優名".to_string();
    character.simple_description = "主人公の説明".to_string();
}
```

### チャプターの追加

```rust
// チャプターを追加
project.data.chapters.add_chapter("第1章");
project.data.chapters.add_chapter("第2章");
```

### 台詞の追加

```rust
use buriki_system::model::ScriptLine;

// キャラクターIDを取得
let character_id = project.data.get_id_by_character("主人公").unwrap();
let chapter_id = project.data.get_id_by_chapter("第1章").unwrap();

// チャプターを追加
project.data.lines.push(ScriptLine::new_chapter(chapter_id));

// 台詞を追加
project.data.lines.push(ScriptLine::new_dialogue(character_id, "こんにちは！"));

// ナレーションを追加
project.data.lines.push(ScriptLine::new_narration("物語は始まった。"));

// ト書きを追加
project.data.lines.push(ScriptLine::new_stage_direction("主人公が登場する"));
```

### ファイルの保存と読み込み

```rust
use buriki_system::core::{save, load};

// Markdown形式で保存
save(&project.data, "my_scenario.md")?;

// ファイルから読み込み
let loaded_data = load("my_scenario.md")?;
```

### PDF出力

```rust
use buriki_system::core::export;

// PDF形式でエクスポート
export(&project.data, "my_scenario.pdf")?;
```

## データ構造

### ProjectState
プロジェクト全体の状態を管理する最上位の構造体。

```rust
pub struct ProjectState {
    pub data: ProjectData,          // プロジェクトデータ
    pub record: Record<ProjectEdit>, // Undo/Redo履歴
}
```

### ProjectData
プロジェクトの実際のデータを保持する構造体。

```rust
pub struct ProjectData {
    pub version: &'static str,       // ファイルバージョン
    pub font_path: Option<PathBuf>,  // フォントパス
    pub scenario: Scenario,          // シナリオ情報
    pub lines: Lines,                // 台本の行
    pub characters: Characters,      // キャラクター一覧
    pub chapters: Chapters,          // チャプター一覧
}
```

### スクリプトラインの種類

```rust
pub enum KindScriptLine {
    None,           // なし
    Dialogue,       // 台詞行
    Narration,      // ナレーション行
    StageDirection, // ト書き行
    Chapter,        // チャプター行
    Bgm,           // BGM行
    Se,            // 効果音行
}
```

## Undo/Redo機能

編集操作をUndoパターンで管理します。

```rust
use buriki_system::model::ProjectEdit;

// 編集を追加
let edit = ProjectEdit::EditScenarioTitle("新しいタイトル".to_string());
project.record.edit(&mut project.data, edit);

// Undo
project.record.undo(&mut project.data);

// Redo
project.record.redo(&mut project.data);
```

サポートされている編集操作：
- スクリプトライン編集（ID、内容、パス）
- ライン操作（追加、削除、移動）
- シナリオ情報編集
- キャラクター操作（追加、削除、編集）
- チャプター操作（追加、削除、編集）

## ファイルフォーマット

### Markdown形式

保存されるMarkdownファイルは以下の構造を持ちます：

```markdown
---
version: 0.1.0
---

# 脚本情報

## タイトル
私の台本

## 脚本家
作者名

## 簡略説明
簡単な説明

# キャラクター情報

## 主人公
- 役者: 声優名
- 簡略説明: 主人公の説明

## ヒロイン
- 役者: 声優2
- 簡略説明: ヒロインの説明

# チャプター情報

## 第1章
- 簡略説明: 物語の始まり

# シナリオ

## 第1章

主人公:こんにちは！
N:物語は始まった。
SD:主人公が登場する
```

詳細な形式については [SAVE_USAGE.md](SAVE_USAGE.md) および `output/example.md` を参照してください。

## サンプルデータ

サンプルデータを生成するヘルパーメソッドが用意されています：

```rust
// サンプルプロジェクトを作成
let project = ProjectState::sample();

// 番号付きキャラクターを生成
let project = ProjectState::number_sample();

// サンプルキャラクターを生成
let characters = Characters::sample();
```

## バージョン管理

ファイルのバージョンは以下で定義されています：

```rust
pub const FILE_VERSION: &str = "0.1.0";
```

ロード時に自動的にバージョンを判定し、適切なローダーを使用します。

## テスト

```bash
cd src/buriki-system
cargo test
```

## 出力例

実際の出力例は以下のファイルで確認できます：
- `output/example.md` - 標準的な出力例
- `output/create_example.md` - 作成例
- `output/pdf条件.md` - PDF出力の条件説明

## ライセンス

このプロジェクトのライセンスについては [LICENSE](LICENSE) ファイルを参照してください。

## 貢献

バグ報告や機能提案は Issue でお願いします。

## 関連プロジェクト

このライブラリは **Buriki-Actor** プロジェクトのコアモジュールとして開発されています。
