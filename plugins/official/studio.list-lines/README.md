# 清单分行 · List to lines

[插件详情 · Details](https://plugins.snapling.net/?lang=zh-CN#id=studio.list-lines) · [下载 · Download](https://plugins.snapling.net/plugins/official/studio.list-lines/studio.list-lines.snapling) · Snapling 0.9.0+ · 搜索 `splitlist`

把逗号、顿号、分号或竖线分隔的名单转成每行一项，保留空项和重复项。Split on commas, semicolons, 、 or |. Keep empty entries and duplicates.

リストを行に分割 · コンマ、読点、セミコロン、縦線で改行します。空の項目と重複も残します。

목록 줄 나누기 · 쉼표, 모점(、), 세미콜론, 세로줄로 항목을 나눕니다. 빈 항목과 중복도 유지합니다.

本机处理，无需密钥。Local only. 端末内で処理します。기기에서만 처리합니다.

## 输入 · Input

```text
杭州市，New York、東京；서울 | 杭州市
```

## 输出 · Output

```text
杭州市
New York
東京
서울
杭州市
```

适用于简单清单。连续空白会合并，不解析 CSV 引号或数值中的千分位。Simple lists only. Whitespace collapses. Quotes and thousands separators are not parsed.
