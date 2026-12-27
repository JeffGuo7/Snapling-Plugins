# 库存核对 · Inventory check · 在庫照合 · 재고 대조

[下载插件 / Get plugin](https://plugins.snapling.net/#id=shopdesk.inventory-check) · [Windows x64 · Snapling ≥ 0.10.0](https://snapling.net/) · MIT

[自愿反馈 · Feedback · フィードバック · 의견 보내기](https://github.com/JeffGuo7/Snapling-Plugins/issues/new?template=inventory.yml) · 公开，请只用虚构数据。Public, fictional examples only.

## 中文

在轻划里搜 `SKU`，点「载入示例」。原表 A 与新表 B 的顺序可以不同。示例里 TS-001 从 48 变成 45，差值是 −3。SOCK-2 在原表出现两次，列入待复核。

1. 同时拖入两张表，或分别点「选取文件」「粘贴」。检查 A、B 对应的文件名、工作表、表头、货号列和数量列。
2. 默认显示差异。用 Ctrl+F 搜货号，点任一行查看原始行号。仅 A、仅 B 代表单边缺项，缺项不算零。重复、负数、空货号、公式和无法判读的数量需复核，不自动合并。
3. 点「导出 Excel」或按 Ctrl+S，将当前筛选的**所有页**写入新文件。重复货号逐行列出。要保留货号前导零，请用 Excel 导出，粘贴纯文本时目标应用可能自动转成数字。

仅在本机读取你选择或粘贴的内容，不调用模型，不改原表。支持普通 XLSX、UTF-8 CSV 和 TSV。工作簿导入可见工作表，包括其中隐藏的行。货号去掉首尾空白后区分大小写。数量使用小数点，最多 15 位整数、6 位小数。每份最多 16 MiB、10 万个非空行、128 列、100 万个单元格。复杂、超限或含公式的表，请先将目标列粘贴为值。首次核对建议抽查几个货号。

<img src="../../../previews/inventory-check.png" width="800" alt="库存核对示例，查看两张表的变化和需复核项">

## English

Search for `SKU` and choose **Try sample**. TS-001 goes from 48 to 45, a difference of −3. SOCK-2 occurs twice in A and needs review.

1. Drop two files or paste each table separately. Check the baseline A, new count B, sheet, header, SKU and quantity columns. Row order can differ.
2. Filter by status or use Ctrl+F to find an SKU. Click a row for source row numbers. A missing side stays blank. Duplicate IDs, negative stock, missing IDs, formulas and invalid quantities need review.
3. Use Ctrl+S to save all pages of filtered results to a new workbook. Duplicates get separate rows. Export to Excel to preserve leading zeros.

Local only. No model calls or edits to the source files. Use standard XLSX, UTF-8 CSV or TSV. Visible sheets include hidden rows. Trimmed IDs are case-sensitive. Use a decimal point with up to 15 integer and 6 fractional digits. Each input can contain up to 16 MiB, 100,000 non-empty rows, 128 columns and one million cells. For complex sheets, paste the two columns as values.

## 日本語

`SKU` を検索し「サンプルを試す」を選びます。TS-001 は 48 から 45 に減り、差は −3 です。A に2件ある SOCK-2 は要確認になります。

2つのファイルをドロップするか、表を個別に貼り付けます。元の表 A と新しい表 B の順番、シート、見出し、品番と数量の列を確認してください。並び順が違っても照合できます。Ctrl+F で品番を検索し、行をクリックすると元の行番号を確認できます。片側のみの品番はゼロとして扱いません。重複、負数、品番の欠落、数式、不正な数量は要確認です。Ctrl+S で絞り込んだ全ページを新しい Excel ブックに保存します。重複行は個別に出力されます。

処理は端末内のみで、元ファイルは変更しません。通常の XLSX、UTF-8 の CSV・TSV に対応します。表示シートの非表示行も対象です。品番は前後の空白を除いて大文字と小文字を区別します。数量は整数部15桁、小数部6桁までです。各表の上限は 16 MiB、空白以外の10万行、128列、100万セルです。複雑な表では対象列を値として貼り付けてください。

## 한국어

`SKU`를 검색한 뒤 예시를 불러오세요. TS-001은 48개에서 45개로 줄어 차이가 −3입니다. A에 두 번 나오는 SOCK-2는 검토 대상으로 표시됩니다.

두 파일을 끌어 놓거나 각 표를 따로 붙여 넣으세요. 기존 표 A와 새 표 B의 순서, 시트, 머리글, 상품 코드와 수량 열을 확인하세요. 행 순서가 달라도 됩니다. Ctrl+F로 코드를 검색하고 행을 클릭하면 원본 행 번호를 볼 수 있습니다. 한쪽에 없는 코드는 0으로 계산하지 않습니다. 중복, 음수, 빈 코드, 수식과 잘못된 수량은 검토가 필요합니다. Ctrl+S로 필터링된 모든 페이지를 새 Excel 파일에 저장하세요. 중복 행은 따로 내보냅니다.

기기에서만 처리하며 원본을 바꾸지 않습니다. 일반 XLSX, UTF-8 CSV 및 TSV를 지원합니다. 표시된 시트의 숨겨진 행도 포함합니다. 코드 양끝의 공백을 제거하고 대소문자를 구분합니다. 수량은 정수부 15자리, 소수부 6자리까지 지원합니다. 각 입력의 한도는 16 MiB, 비어 있지 않은 행 10만 개, 열 128개, 셀 100만 개입니다. 복잡한 시트는 해당 열의 값만 붙여 넣으세요.
