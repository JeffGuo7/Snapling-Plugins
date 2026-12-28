# HTML 文本转义 · Escape HTML text

[插件详情 · Details](https://plugins.snapling.net/?lang=zh-CN#id=studio.html-escape) · [下载 · Download](https://plugins.snapling.net/plugins/official/studio.html-escape/studio.html-escape.snapling) · Snapling 0.9.0+ · 搜索 `html`

把 &、尖括号和单双引号转成 HTML 实体，方便在网页正文中展示代码。Show code as text on a page by escaping ampersands, angle brackets and both quotes.

HTML 文字のエスケープ · コードを本文に表示できるように、&、山括弧、引用符を文字参照に変換します。

HTML 문자 이스케이프 · 코드를 본문에 표시할 수 있도록 앰퍼샌드, 꺾쇠괄호와 따옴표를 HTML 엔티티로 바꿉니다.

本机处理，无需密钥。Local only. 端末内で処理します。기기에서만 처리합니다.

## 输入 · Input

```text
<b title="A&B">Hi</b>
```

## 输出 · Output

```text
&lt;b title=&quot;A&amp;B&quot;&gt;Hi&lt;/b&gt;
```

只对原文执行一次，已有实体会再次转义。仅用于 HTML 正文。Apply once to raw text. Existing entities are escaped again. For HTML text only.
