# save関数の使用方法

`buriki_system::core::save`モジュールは、ProjectDataをMarkdown形式で保存します。

## 基本的な使用方法

```rust
use buriki_system::core::save;
use buriki_system::model::ProjectState;

// プロジェクトを作成または取得
let project = ProjectState::number_sample();

// Markdown形式で保存（ProjectDataを渡す）
save(&project.data, "output.md")?;
```

## 設計思想

**最小依存の原則**
`save`関数は純粋なドメインデータ（`ProjectData`）のみを扱います：
- ✅ **保存すべきもの**: シナリオ、キャラクター、チャプター、台詞データ
- ❌ **保存しないもの**: Undo/Redo履歴（セッション固有の状態）

この設計により：
- ファイルフォーマットがシンプル
- コア層がアプリケーション層（`ProjectState`）に依存しない
- ファイル読み込み時も純粋な`ProjectData`を返せる

## 出力形式

`save`関数は以下の形式でMarkdownファイルを出力します：

1. **YAMLフロントマター**
   ```yaml
   ---
   version: 0.0.0
   ---
   ```

2. **脚本情報セクション**
   - 脚本名
   - 脚本家
   - 簡略説明
   - 詳細説明

3. **キャラクター情報セクション**
   - 各キャラクターについて以下を記載：
     - キャラクター名
     - 役者名
     - 簡略説明
     - 詳細説明

4. **チャプター情報セクション**
   - 各チャプターについて以下を記載：
     - チャプターのタイトル
     - 簡略説明
     - 詳細説明

5. **シナリオセクション**
   - チャプターごとにスクリプトラインを記載
   - 各行は以下の形式：
     - `キャラクター名:台詞` - 台詞行
     - `N:本文` - ナレーション
     - `SD:本文` - ト書き
     - `BGM:[説明](ファイルパス)` - BGM
     - `SE:[説明](ファイルパス)` - 効果音

## 出力例

詳細な出力例は `Output/example.md` を参照してください。
