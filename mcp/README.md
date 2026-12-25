# MCP 調用說明 / MCP Invocation — taiwan-idf

台灣降雨頻率 / IDF 工具 / Taiwan Rainfall Frequency / IDF Tool · Creator: HHHuang · MIT

## 現況（誠實標示）/ Current state

**本 repo 未內建 MCP server**，也未發布 MCP 套件。服務本體是本機 HTTP（Rust axum，`http://127.0.0.1:8902`）；AI Agent 目前應直接以 HTTP/curl 呼叫（見 [../SKILL.md](../SKILL.md) 與 [../docs/API.md](../docs/API.md)）。若你的 MCP host 需要 tool 介面，可用任一通用 HTTP-to-MCP wrapper 把下表端點逐一映射為 tool；映射是呼叫端設定，不是本 repo 提供的程式。

**This repo does not ship an MCP server.** Call the local HTTP API directly, or map the endpoints below to tools with a generic HTTP-to-MCP wrapper on the caller side.

## 建議 tool 映射 / Suggested tool mapping

| Tool 名稱（建議） | 對應 HTTP | 用途 |
|---|---|---|
| `taiwan_idf_get_api_health` | GET `/api/health` | 健康檢查 |
| `taiwan_idf_get_api_stations` | GET `/api/stations` | 範例站Horner參數 |
| `taiwan_idf_post_api_idf` | POST `/api/idf` | IDF表 |
| `taiwan_idf_post_api_hyetograph` | POST `/api/hyetograph` | 交替區塊法設計雨型 |
| `taiwan_idf_post_api_rational` | POST `/api/rational` | 合理化公式尖峰流量 |

## Wrapper 設定要點 / Wrapper configuration notes

- Base URL 固定 `http://127.0.0.1:8902`；先以 `GET /api/health` 健康檢查，服務未啟動時回報錯誤，不要回傳假造資料。
- Tool 的 input schema 直接採 [../docs/API.md](../docs/API.md) 表格的「輸入」欄；輸出原樣回傳 JSON/CSV/GeoJSON，錯誤時回傳 HTTP 狀態碼與錯誤訊息。
- 寫入型端點（POST/PUT）若有覆寫或持久化效果，wrapper 應標示為需確認操作，不要自動重試。
- 金鑰類參數（如有）只能由使用者當次提供或經環境變數注入 wrapper，**不得**寫入 wrapper 設定檔後 commit、不得寫入本 repo 任何檔案；文件與範例一律佔位符。
- 服務僅綁 127.0.0.1；wrapper 與服務應在同一台機器，不要為了遠端 MCP 把服務改綁公網位址。

## 設定範例 / Configuration example（通用 wrapper 概念示意，非本 repo 提供的程式）

```json
{
  "mcpServers": {
    "taiwan-idf": {
      "command": "<your-http-to-mcp-wrapper>",
      "args": ["--base-url", "http://127.0.0.1:8902"],
      "env": {}
    }
  }
}
```

實際欄位依你使用的 MCP host / wrapper 文件為準；重點是 base URL 指向本機服務且不內嵌任何金鑰。

## 直接呼叫範例 / Direct call examples

```bash
curl http://127.0.0.1:8902/api/health
curl http://127.0.0.1:8902/api/stations
curl -X POST http://127.0.0.1:8902/api/idf -H 'content-type: application/json' \
  -d '{"params":[{"return_period":10,"a":750.704,"b":9.623,"c":0.554}],"durations_min":[5,10,30,60,1440],"climate_factor":1.14}'
curl -X POST http://127.0.0.1:8902/api/hyetograph -H 'content-type: application/json' \
  -d '{"a":750.704,"b":9.623,"c":0.554,"duration_min":1440,"interval_min":10,"climate_factor":1.0}'
curl -X POST http://127.0.0.1:8902/api/rational -H 'content-type: application/json' \
  -d '{"runoff_coeff":0.8,"area_ha":10,"a":750.704,"b":9.623,"c":0.554,"tc_min":30,"climate_factor":1.0}'
```

## 限制 / Limitations

- 範例站參數為公開文獻抄錄值，可能非最新成果；設計前務必核對主管機關公告/核定參數。
- 氣候加成為全球情境敏感度分析，非官方設計係數。
- 合理化公式適用小集水區；大面積或需歷線演算者應採單位歷線等方法並依規範判斷。
- 本工具不做頻率分析本身（不由雨量紀錄率定a、b、c），參數須由使用者提供或採範例站。
- 僅綁127.0.0.1、無登入；對外提供服務前請自行加反向代理與存取控制。
