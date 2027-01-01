<p align="center"><img src="site/icons/swift.svg" width="72" alt="Snapling"></p>
<h1 align="center">Snapling 플러그인</h1>
<p align="center"><a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.ja.md">日本語</a> · <strong>한국어</strong></p>
<p align="center">브라우저에서 로컬 도구를 먼저 써 보고 필요한 도구만 앱 내 스토어에서 설치하세요.</p>
<p align="center"><strong><a href="https://plugins.snapling.net/?lang=ko-KR">플러그인 둘러보기</a></strong> · <a href="https://snapling.net/ko/">공식 사이트</a> · <a href="https://github.com/JeffGuo7/Snapling">앱 소스 코드</a> · <a href="skills/snapling-plugin/SKILL.md">제작 스킬</a> · <a href="CONTRIBUTING.md">기여 가이드</a> · <a href="https://snapling.net/ko/#contact">개발자 문의</a></p>

[![플러그인 목록의 검색, 필터, 미리 보기 및 다운로드](previews/catalog-ko.png)](https://plugins.snapling.net/?lang=ko-KR)

## 설치 방법

<kbd>/</kbd> 키로 검색창에 커서를 놓고 네 가지 언어로 이름, 설명, 별칭 또는 제작자를 검색하세요. <kbd>Page Up</kbd>과 <kbd>Page Down</kbd>으로 페이지를 이동합니다. 공유 링크에는 검색어가 포함되지 않습니다.

1. 플러그인 이름을 눌러 예시와 데이터 전송 대상을 확인하세요. 다운로드할 때 파일 크기와 SHA-256을 검사합니다.
2. Windows에서 `.snapling` 파일을 두 번 클릭하고 내용을 검토한 뒤 추가하세요. 0.9.0부터 플러그인 화면에 파일을 끌어 놓거나 Ctrl + I로 여러 파일을 선택할 수 있습니다.
3. Alt + Q로 검색하고 Enter로 실행하세요. 플러그인 목록에서 Ctrl + D를 누르면 홈에 고정됩니다.

[JSON 정렬](https://plugins.snapling.net/?lang=ko-KR#id=example.json)을 비롯한 로컬 도구 12개를 설치 전에 사용해 보세요. 예시를 수정하면 바로 결과를 볼 수 있습니다. 입력한 내용은 브라우저 안에서만 처리됩니다.

[Snapling 0.19.0](https://snapling.net/ko/#start)은 플러그인 34개를 모두 지원합니다. 0.8을 사용 중이라면 [구버전 호환 목록](https://plugins.snapling.net/?lang=ko-KR#v=0.8)에서 텍스트 도구 18개를 받을 수 있습니다. 같은 플러그인은 한 버전만 설치하세요.

음성은 미디어 처리, 중복은 주문 검사, 코드는 코드 정리를 먼저 설치하세요.

화면은 중국어, 영어, 일본어, 한국어로 제공됩니다. 이전 버전에서는 [0.14](https://plugins.snapling.net/?lang=ko-KR#v=0.14) 또는 0.11–0.13을 선택해 호환 플러그인을 확인하세요.

세 플랫폼에서 모두 앱 내 스토어로 설치할 수 있습니다. 더빙을 수동 설치하려면 시스템에 맞는 `.slc`와 `.snapling`을 같은 폴더에 저장하고 `.snapling`만 가져오세요.

Alt + Q로 플러그인 스토어를 열고 도구를 검색해 설치하거나 업데이트하세요. 권한을 확인한 후 바로 실행하거나 Ctrl + D로 홈에 고정할 수 있습니다.

**새 기능 · 더빙**　앱 내 스토어에서 `tts`를 검색하세요. Kokoro는 표준 중국어와 영어 더빙을, ZipVoice는 표준 중국어 음성 복제를 지원합니다. 본인 또는 허가받은 목소리만 사용하세요. [ZipVoice 사전 학습 모델](https://huggingface.co/k2-fsa/ZipVoice)은 비상업적 용도로만 사용할 수 있습니다(CC BY-NC).

## 공식 플러그인

| 상세 정보 및 다운로드 | 검색어 | 실행 방식 | 소스 |
| --- | --- | --- | --- |
| [코드 정리 · 0.19](https://plugins.snapling.net/?lang=ko-KR#id=example.codes) | `codetidy` | 작업 | [가이드](plugins/official/example.codes/) |
| [미디어 처리 · 0.19](https://plugins.snapling.net/?lang=ko-KR#id=example.media-lab) | `medialab` | 작업 | [가이드](plugins/official/example.media-lab/) |
| [주문 검사 · 0.19](https://plugins.snapling.net/?lang=ko-KR#id=example.order-check) | `ordercheck` | 작업 | [가이드](plugins/official/example.order-check/) |
| [재고 알림 · 0.19](https://plugins.snapling.net/?lang=ko-KR#id=example.stock-check) | `stockalert` | 작업 | [가이드](plugins/official/example.stock-check/) |
| [로컬 보고서 · 0.19](https://plugins.snapling.net/?lang=ko-KR#id=example.reports) | `reportkit` | 작업 | [가이드](plugins/official/example.reports/) |
| [더빙 · 0.15](https://plugins.snapling.net/?lang=ko-KR#id=studio.voiceover) | `tts` | 로컬 구성 요소 | [음성 팩 및 동의](plugins/official/studio.voiceover/) |
| [텍스트 비교](https://plugins.snapling.net/?lang=ko-KR#id=studio.text-diff) | `diff` | 로컬 | [파일](plugins/official/studio.text-diff/) |
| [파일 검색 · 0.14](https://plugins.snapling.net/?lang=ko-KR#id=studio.file-search) | `파일 찾기` | 로컬 | [파일](plugins/official/studio.file-search/) |
| [최근 스크린샷 · 0.14](https://plugins.snapling.net/?lang=ko-KR#id=studio.recent-shots) | `캡처 기록` | 로컬 | [파일](plugins/official/studio.recent-shots/) |
| [클립보드 보관함 · 0.14](https://plugins.snapling.net/?lang=ko-KR#id=studio.clip-shelf) | `문구 보관` | 로컬 | [파일](plugins/official/studio.clip-shelf/) |
| [QR 코드 생성](https://plugins.snapling.net/?lang=ko-KR#id=studio.qr-code) | `qr` | 로컬 | [파일](plugins/official/studio.qr-code/) |
| [일괄 이름 변경](https://plugins.snapling.net/?lang=ko-KR#id=studio.batch-rename) | `batchrename` | 로컬 | [파일](plugins/official/studio.batch-rename/) |
| [이미지 일괄 처리](https://plugins.snapling.net/?lang=ko-KR#id=studio.batch-images) | `图片压缩` | 로컬 | [파일](plugins/official/studio.batch-images/) |
| [PDF 도구](https://plugins.snapling.net/?lang=ko-KR#id=studio.pdf-tools) | `pdf` | 로컬 | [파일](plugins/official/studio.pdf-tools/) |
| [재고 대조](https://plugins.snapling.net/?lang=ko-KR#id=shopdesk.inventory-check) | `SKU` | 로컬 표 | [파일](plugins/official/shopdesk.inventory-check/) |
| [LAN 파일 전송](https://plugins.snapling.net/?lang=ko-KR#id=studio.lan-transfer) | `lan` | LAN | [파일](plugins/official/studio.lan-transfer/) |
| [JSON 정렬](https://plugins.snapling.net/?lang=ko-KR#id=example.json) | `json` | 로컬 | [파일](plugins/official/example.json/) |
| [JSON 압축](https://plugins.snapling.net/?lang=ko-KR#id=studio.json-minify) | `minify` | 로컬 | [파일](plugins/official/studio.json-minify/) |
| [글자 수 세기](https://plugins.snapling.net/?lang=ko-KR#id=studio.character-count) | `count` | 로컬 | [파일](plugins/official/studio.character-count/) |
| [공백 정리](https://plugins.snapling.net/?lang=ko-KR#id=studio.tidy-space) | `squeeze` | 로컬 | [파일](plugins/official/studio.tidy-space/) |
| [목록 줄 나누기](https://plugins.snapling.net/?lang=ko-KR#id=studio.list-lines) | `splitlist` | 로컬 | [파일](plugins/official/studio.list-lines/) |
| [제목을 파일 이름으로](https://plugins.snapling.net/?lang=ko-KR#id=studio.filename) | `filename` | 로컬 | [파일](plugins/official/studio.filename/) |
| [숫자를 반각으로](https://plugins.snapling.net/?lang=ko-KR#id=studio.halfwidth-numbers) | `halfnum` | 로컬 | [파일](plugins/official/studio.halfwidth-numbers/) |
| [HTML 문자 이스케이프](https://plugins.snapling.net/?lang=ko-KR#id=studio.html-escape) | `html` | 로컬 | [파일](plugins/official/studio.html-escape/) |
| [슬러그 만들기](https://plugins.snapling.net/?lang=ko-KR#id=example.slug) | `slug` | 로컬 | [파일](plugins/official/example.slug/) |
| [URL 인코딩](https://plugins.snapling.net/?lang=ko-KR#id=studio.url-encode) | `encode` | 로컬 | [파일](plugins/official/studio.url-encode/) |
| [URL 디코딩](https://plugins.snapling.net/?lang=ko-KR#id=studio.url-decode) | `decode` | 로컬 | [파일](plugins/official/studio.url-decode/) |
| [신상품 라벨](https://plugins.snapling.net/?lang=ko-KR#id=shopdesk.new-product-title) | `xinpin` | 로컬 | [파일](plugins/official/shopdesk.new-product-title/) |
| [대화에서 할 일 추출](https://plugins.snapling.net/?lang=ko-KR#id=studio.action-items) | `todo` | AI 모델 | [파일](plugins/official/studio.action-items/) |
| [업무 메모로 주간 보고 작성](https://plugins.snapling.net/?lang=ko-KR#id=studio.work-report) | `weekly` | AI 모델 | [파일](plugins/official/studio.work-report/) |
| [코드 이름 짓기](https://plugins.snapling.net/?lang=ko-KR#id=studio.code-names) | `naming` | AI 모델 | [파일](plugins/official/studio.code-names/) |
| [핵심 요약](https://plugins.snapling.net/?lang=ko-KR#id=studio.summary) | `summary` | AI 모델 | [파일](plugins/official/studio.summary/) |
| [원문 교정](https://plugins.snapling.net/?lang=ko-KR#id=studio.proofread) | `proofread` | AI 모델 | [파일](plugins/official/studio.proofread/) |
| [중국어 다듬기](https://plugins.snapling.net/?lang=ko-KR#id=example.polish) | `polish` | AI 모델 | [파일](plugins/official/example.polish/) |

**로컬**은 기기에서 처리합니다. **AI 모델**은 실행할 때마다 확인을 거쳐 설정한 서비스에 입력과 지시문을 보냅니다. 요금이 발생할 수 있습니다. **LAN**은 공유를 시작한 뒤 같은 서브넷에서 링크를 가진 사람에게 업로드와 다운로드를 허용합니다. 암호화되지 않은 HTTP를 사용하므로 신뢰할 수 있는 네트워크에서만 사용하세요. 공유 종료 전에 받은 파일을 저장하세요.

## 제작 및 공유

[기여 가이드](CONTRIBUTING.md) · [명령줄 도구](scripts/submit.py)

[제작 스킬](skills/snapling-plugin/) 폴더 전체를 AI 에이전트에 전달하고 입력과 출력 예시를 알려 주세요. [예제 파일](skills/snapling-plugin/assets/)을 직접 편집해도 됩니다. 파일 크기는 32 KiB 이하로 유지하고 스크립트와 API 키는 넣지 마세요.

제출 화면에서 파일을 로컬로 미리 보고 검토한 초안을 [공개 양식](https://github.com/JeffGuo7/Snapling-Plugins/issues/new?template=submit.yml)에 붙여 넣으세요. 재배포 권한이 불분명하면 [원작자 링크](https://github.com/JeffGuo7/Snapling-Plugins/issues/new?template=recommend.yml)만 추천하세요.

[목록 JSON](catalog.json) · [릴리스](https://github.com/JeffGuo7/Snapling-Plugins/releases) · [MIT](LICENSE) · 커뮤니티 플러그인에는 각각의 라이선스가 적용됩니다.

## 문의 및 피드백

- **<a href="mailto:guojeff7@gmail.com">guojeff7@gmail.com</a>**  사용 문의나 협업 제안, 비공개로 나누고 싶은 의견은 이메일로 보내 주세요.
- **[플러그인 문제 신고](https://github.com/JeffGuo7/Snapling-Plugins/issues/new)**  플러그인 이름과 Snapling 버전, 재현 방법을 알려 주세요.

GitHub에 등록한 내용은 공개됩니다. 본문과 스크린샷에서 API 키와 개인 정보를 지워 주세요.
