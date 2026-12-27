# Snapling 플러그인

[简体中文](README.md) · [English](README.en.md) · [日本語](README.ja.md) · 한국어

[플러그인 목록](https://plugins.snapling.net/?lang=ko-KR) · [공식 사이트](https://snapling.net/ko/) · [앱 소스 코드](https://github.com/JeffGuo7/Snapling) · [제작 스킬](skills/snapling-plugin/) · [기여 가이드](CONTRIBUTING.md)

1. 플러그인 이름을 눌러 예시와 데이터 전송 대상을 확인하세요. 다운로드할 때 파일 크기와 SHA-256을 검사합니다.
2. Windows에서 `.snapling` 파일을 두 번 클릭하고 내용을 검토한 뒤 추가하세요. 0.9.0부터 플러그인 화면에 파일을 끌어 놓거나 Ctrl + I로 여러 파일을 선택할 수 있습니다.
3. Alt + Q로 검색하고 Enter로 실행하세요. 플러그인 목록에서 Ctrl + D를 누르면 홈에 고정됩니다.

[JSON 정렬](https://plugins.snapling.net/?lang=ko-KR#id=example.json)을 비롯한 로컬 도구 8개를 설치 전에 사용해 보세요. 예시를 수정하면 바로 결과를 볼 수 있습니다. 입력한 내용은 브라우저 안에서만 처리됩니다.

[Windows용 Snapling 0.9.1](https://snapling.net/ko/#start)은 기본 목록의 플러그인 12개를 모두 지원합니다. 다국어 표시, 일괄 가져오기, LAN 파일 전송을 사용할 수 있습니다. 0.8을 사용 중이라면 [구버전 호환 목록](https://plugins.snapling.net/?lang=ko-KR#v=0.8)에서 텍스트 도구 11개를 받을 수 있습니다. 같은 플러그인은 한 버전만 설치하세요.

| 상세 정보 및 다운로드 | 검색어 | 실행 방식 | 소스 |
| --- | --- | --- | --- |
| [LAN 파일 전송](https://plugins.snapling.net/?lang=ko-KR#id=studio.lan-transfer) | `lan` | LAN | [Files](plugins/official/studio.lan-transfer/) |
| [JSON 정렬](https://plugins.snapling.net/?lang=ko-KR#id=example.json) | `json` | Local | [Files](plugins/official/example.json/) |
| [JSON 압축](https://plugins.snapling.net/?lang=ko-KR#id=studio.json-minify) | `minify` | Local | [Files](plugins/official/studio.json-minify/) |
| [글자 수 세기](https://plugins.snapling.net/?lang=ko-KR#id=studio.character-count) | `count` | Local | [Files](plugins/official/studio.character-count/) |
| [공백 정리](https://plugins.snapling.net/?lang=ko-KR#id=studio.tidy-space) | `squeeze` | Local | [Files](plugins/official/studio.tidy-space/) |
| [슬러그 만들기](https://plugins.snapling.net/?lang=ko-KR#id=example.slug) | `slug` | Local | [Files](plugins/official/example.slug/) |
| [URL 인코딩](https://plugins.snapling.net/?lang=ko-KR#id=studio.url-encode) | `encode` | Local | [Files](plugins/official/studio.url-encode/) |
| [URL 디코딩](https://plugins.snapling.net/?lang=ko-KR#id=studio.url-decode) | `decode` | Local | [Files](plugins/official/studio.url-decode/) |
| [신상품 라벨](https://plugins.snapling.net/?lang=ko-KR#id=shopdesk.new-product-title) | `xinpin` | Local | [Files](plugins/official/shopdesk.new-product-title/) |
| [핵심 요약](https://plugins.snapling.net/?lang=ko-KR#id=studio.summary) | `summary` | Model | [Files](plugins/official/studio.summary/) |
| [원문 교정](https://plugins.snapling.net/?lang=ko-KR#id=studio.proofread) | `proofread` | Model | [Files](plugins/official/studio.proofread/) |
| [중국어 다듬기](https://plugins.snapling.net/?lang=ko-KR#id=example.polish) | `polish` | Model | [Files](plugins/official/example.polish/) |

**Local**은 기기에서 처리합니다. **Model**은 실행할 때마다 확인을 거쳐 설정한 서비스에 입력과 지시문을 보냅니다. 요금이 발생할 수 있습니다. **LAN**은 공유를 시작한 뒤 같은 서브넷에서 링크를 가진 사람에게 업로드와 다운로드를 허용합니다. 암호화되지 않은 HTTP를 사용하므로 신뢰할 수 있는 네트워크에서만 사용하세요. 공유 종료 전에 받은 파일을 저장하세요.

제출 화면에서 파일을 로컬로 미리 보고 검토한 초안을 [공개 양식](https://github.com/JeffGuo7/Snapling-Plugins/issues/new?template=submit.yml)에 붙여 넣으세요. 재배포 권한이 불분명하면 [원작자 링크](https://github.com/JeffGuo7/Snapling-Plugins/issues/new?template=recommend.yml)만 추천하세요.

[MIT](LICENSE) · 커뮤니티 플러그인에는 각각의 라이선스가 적용됩니다.
