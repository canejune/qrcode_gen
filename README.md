# QR Code Generator (Rust)

Rust로 작성된 고성능 CLI 기반 QR 코드 생성 프로그램입니다. URL이나 텍스트를 입력받아 터미널에 아름다운 ASCII/Unicode QR 코드로 렌더링하고 PNG 또는 SVG 파일 형태로 저장할 수 있습니다.

## 🚀 주요 기능 (Features)

- **터미널 QR 렌더링**: 터미널 콘솔에 유니코드(Dense1x2) 아트 QR 코드를 직접 출력하여 즉각 확인 가능.
- **다양한 포맷 지원**: PNG 및 SVG 이미지 확장자를 자동 감지하여 해당 포맷으로 저장.
- **오류 정정 수준 (ECC Level) 옵션**: Low (`L`), Medium (`M`), Quartile (`Q`), High (`H`) 지원.
- **인터랙티브 모드**: CLI 인자 없이 실행 시 사용자에게 대화형으로 URL/텍스트를 입력받음.
- **크기 지정 지원**: 원하는 이미지 최소 해상도(px) 설정 가능.

## 📦 설치 및 빌드 (Build & Install)

### 사전 요구 사항
- [Rust & Cargo](https://www.rust-lang.org/) (1.75 이상 권장)

### 프로젝트 빌드
```bash
git clone https://github.com/canejune/qrcode_gen.git
cd qrcode_gen
cargo build --release
```

빌드된 실행 파일은 `target/release/qrcode_gen` 경로에 생성됩니다.

## 🛠️ 사용 방법 (Usage)

### 기본 사용법 (URL을 전달하여 QR 생성)
```bash
cargo run -- "https://github.com/canejune"
```

### 파일명 및 저장 위치 지정 (`-o`, `--output`)
```bash
# PNG로 저장
cargo run -- "https://github.com/canejune" -o my_qr.png

# SVG로 저장
cargo run -- "https://github.com/canejune" -o my_qr.svg
```

### 이미지 크기 조정 (`-s`, `--size`)
```bash
cargo run -- "https://github.com/canejune" -o qr_large.png -s 600
```

### 에러 정정 수준 변경 (`-e`, `--ecc`)
```bash
cargo run -- "https://github.com/canejune" -e H
```

### 터미널 출력 비활성화 (`-q`, `--quiet`)
```bash
cargo run -- "https://github.com/canejune" -q -o quiet_qr.png
```

### 대화형 입력 (인자 없이 실행)
```bash
cargo run
# Enter URL or text to encode into QR code: https://github.com/canejune
```

## 🧪 테스트 (Tests)

유닛 테스트를 실행하려면 다음 명령어를 사용하세요:
```bash
cargo test
```

## 📄 라이선스 (License)

MIT License
