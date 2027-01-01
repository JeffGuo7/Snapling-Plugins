# 库存预警 · Stock alert

Snapling 0.19.0+ · MIT · 1.0.0

## 库存预警

仅检查可用库存和补货线两列整数，返回低于补货线的行号

列名须为「可用库存」「补货线」，每行按两列整数比较，跳过无效值。

- 查找缺货商品 · `example.stock-check/low-stock`

## Stock alert

Find rows below the reorder point using two integer columns

Use integer columns 可用库存 and 补货线. Invalid rows are skipped.

- Find low stock · `example.stock-check/low-stock`

## 在庫アラート

在庫数が発注点を下回る行を確認

整数列「可用库存」「补货线」を比較します。無効な値はスキップします。

- 要発注品を確認 · `example.stock-check/low-stock`

## 재고 알림

재고가 재주문 기준보다 적은 행 확인

정수 열 可用库存 및 补货线을 비교합니다. 잘못된 값은 건너뜁니다.

- 재고 부족 확인 · `example.stock-check/low-stock`

[Snapling · inspections](https://github.com/JeffGuo7/Snapling/tree/v0.19.0/examples/inspections)
