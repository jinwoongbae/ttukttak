# 뚝딱 시리즈

돈 들이지 않고 쓰는 Windows 프로그램 모음. 모두 Rust + egui이고, GPL-3.0입니다.

| 폴더 | 프로그램 | 하는 일 |
|---|---|---|
| [`apps/cad`](apps/cad) | 뚝딱캐드 | 2D/3D CAD. DWG·DXF 열기와 저장 |
| [`apps/doc`](apps/doc) | 뚝딱문서 | 한글(hwp·hwpx)·워드(docx) 문서 열고 고치기 |
| [`apps/clip`](apps/clip) | 뚝딱클립 | 멀티트랙 영상 편집, MP4 내보내기 |
| [`font`](font) | 뚝딱체 | 시리즈가 함께 쓰는 글꼴 (SIL OFL 1.1) |
| [`crates/ui`](crates/ui) | ttukttak-ui | 세 프로그램이 함께 쓰는 화면 요소: 테마(어두운 화면, 글꼴), 뚝딱체 UI 글꼴, 공통 아이콘 |

## 빌드

저장소 전체가 Cargo 작업 공간 하나입니다. 세 프로그램이 같은 `target` 폴더를 함께 써서,
공통 부품(egui 등)은 한 번만 빌드됩니다. 프로그램마다 다른 것은 강조색(캐드 파랑, 문서 초록, 클립 빨강)과
그 프로그램만의 아이콘입니다.

```
cargo run --release -p ttukttak-cad      # 뚝딱캐드
cargo run --release -p ttukttak-doc      # 뚝딱문서
cargo run --release -p ttukttak-clip     # 뚝딱클립
cargo test --workspace                   # 모두 시험
```

프로그램 폴더 안에서 `cargo run --release`를 해도 그 프로그램만 빌드됩니다.
프로그램마다 따로 받아 오는 파일(LibreDWG, 글꼴, FFmpeg)은 각 폴더의 README에 있습니다.

## 버전과 릴리스

버전은 프로그램마다 따로이고, 적는 곳은 그 프로그램의 `Cargo.toml` 한 곳뿐입니다. 설치 파일·zip
이름, exe 속성, 설치 프로그램, 화면 아래 상태 표시줄 맨 오른쪽의 `v0.0.0`이 모두 이것을 따릅니다.

**다른 사람(다른 PC)에게 줄 설치 파일을 만들기 전에 버전부터 올립니다.** 같은 버전 이름으로
내용이 다른 설치 파일이 둘 있으면, 어느 쪽이 깔렸는지 알 수 없습니다.

- 고친 것만 있으면 끝자리(`0.4.2` → `0.4.3`), 새 기능이 있으면 가운데(`0.2.0` → `0.3.0`)
- 버전을 올린 커밋에는 태그를 붙입니다: `cad-v0.4.3`, `doc-v0.3.0`, `clip-v0.1.0`처럼 이름을 앞에
- 태그를 올리면 `.github/workflows/release-<이름>.yml`이 그 프로그램만 빌드해 릴리스를 만듭니다

## 예전 저장소

2026년 12월까지는 프로그램마다 저장소가 따로 있었습니다(`ttukttak-cad`, `ttukttak-doc`,
`ttukttak-clip`). 기록은 모두 이 저장소로 옮겨 왔고, 예전 태그는 `cad-v0.1.0`처럼 이름이 붙었습니다.
