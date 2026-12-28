# 数字转半角 · Half-width numbers

[插件详情 · Details](https://plugins.snapling.net/?lang=zh-CN#id=studio.halfwidth-numbers) · [下载 · Download](https://plugins.snapling.net/plugins/official/studio.halfwidth-numbers/studio.halfwidth-numbers.snapling) · Snapling 0.9.0+ · 搜索 `halfnum`

把全角数字及 ＋－，．％／ 换成半角，保留前导零和单位，不做数值计算。Convert wide digits and ＋－，．％／ to ASCII. Keep leading zeros, text and units.

数字を半角に変換 · 全角数字と ＋－，．％／ を半角にします。先頭のゼロや単位はそのままです。

숫자를 반각으로 · 전각 숫자와 ＋－，．％／ 기호를 반각으로 바꿉니다. 앞자리 0과 단위는 유지합니다.

本机处理，无需密钥。Local only. 端末内で処理します。기기에서만 처리합니다.

## 输入 · Input

```text
编号 ００７／１２　折扣 １２．５％
```

## 输出 · Output

```text
编号 007/12　折扣 12.5%
```

不会换算金额或调整小数点位置。No number parsing, rounding or currency conversion.
