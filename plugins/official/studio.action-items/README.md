# 聊天提待办 · Chat to tasks

[插件详情 · Details](https://plugins.snapling.net/?lang=zh-CN#id=studio.action-items) · [下载 · Download](https://plugins.snapling.net/plugins/official/studio.action-items/studio.action-items.snapling) · Snapling 0.9.0+ · 搜索 `todo`

从对话中提取未完成的任务、负责人和期限，缺失信息标为待确认。Turn a chat into open tasks with owners and deadlines. Flag missing details.

会話からタスクを抽出 · 会話から未完了の作業と担当者、期限を抽出し、不明な点は要確認とします。

대화에서 할 일 추출 · 대화에서 남은 일과 담당자, 기한을 찾아 정리하고 불확실한 항목은 표시합니다.

确认后，轻划会将指令和输入发送给你配置的模型，可能计费。请先移除敏感内容。下方是手写示例，实际输出会因模型而异。

After confirmation, Snapling sends the prompt and input to your provider. Charges may apply. Remove sensitive data first. The example is illustrative.

確認後に指示と入力を設定先のモデルに送信します。料金が発生する場合があります。機密情報は除いてください。出力例は参考用です。

확인하면 지시문과 입력을 설정한 모델에 전송하며 요금이 발생할 수 있습니다. 민감한 정보는 먼저 지워 주세요. 출력은 예시입니다.

## 输入 · Input

```text
封面已交。阿宁周五前确认库存。还有，记得把包装样品寄出去。
```

## 输出 · Output

```text
☐ 确认库存 · 阿宁 · 周五前
☐ 寄出包装样品 · 待确认 · 待确认
```

只生成可复制的清单，不会设置提醒。Creates text only. No reminders are scheduled.
