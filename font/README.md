# 뚝딱체 (Ttukttak)

뚝딱 시리즈(뚝딱문서, 뚝딱 CAD …)가 함께 쓰는 글꼴입니다.

[SUIT](https://github.com/sun-typeface/SUIT)(SUNN, SIL Open Font License 1.1)의 모든
바깥 모서리를 둥글게 깎은 글꼴입니다. 나눔스퀘어를 둥글게 깎은 것이 나눔스퀘어라운드인 것과 같습니다.
한글 모양은 SUIT가 손으로 다듬은 그대로이고, 획 끝과 모서리만 뚝딱 아이콘의 ㄸ처럼 둥글어집니다.
SUIT는 "SUIT"라는 이름을 다른 글꼴에 쓰지 못하게 하므로(Reserved Font Name), 이 글꼴은 뚝딱체라는 이름을 씁니다.

| 굵기 | 바탕 | 모서리 반지름 | 쓰는 곳 |
|---|---|---|---|
| Bold | SUIT Bold | 30 / 1000 | 제목, 짧은 글 |
| Black | SUIT Heavy | 36 / 1000 | 로고, 아이콘, 큰 제목 |
| Outline | Black의 테두리 24 / 1000 | 36 / 1000 | 속이 빈 글씨: 포스터, 큰 제목 |
| Bold Italic | SUIT Bold를 11° 기울임 | 30 / 1000 | 뚝딱 아이콘의 ㄸ처럼 앞으로 기운 글씨 |
| Black Italic | SUIT Heavy를 11° 기울임 | 36 / 1000 | 로고, 포스터, 큰 제목 |

![Bold](dist/specimen-Bold.png)
![Black](dist/specimen-Black.png)
![Outline](dist/specimen-Outline.png)
![Bold Italic](dist/specimen-BoldItalic.png)
![Black Italic](dist/specimen-BlackItalic.png)

## 들어 있는 글자

SUIT에 있는 글자 전부(한글 11,172자, 낱자, 영문, 숫자, 문장 부호와 기호)에 더해, SUIT에 없는
– — • 、 。와 전각 공백을 SUIT의 하이픈·가운뎃점 모양에 맞춰 그려 넣었습니다.

## 만드는 방법

`source/`의 SUIT 글꼴을 읽어, 글자마다 윤곽을 반지름만큼 안으로 줄였다가 둥근 모서리로 다시
키웁니다(기울임 판은 먼저 기울인 뒤 깎아서 모서리가 찌그러지지 않습니다). 볼록한 모서리는 둥글어지고, 곧은 변과 안쪽 모서리는 제자리로 돌아옵니다.
윤곽 연산(skia-pathops)이 가끔 획 일부를 지우거나 엉뚱한 조각을 만들기 때문에, 결과를 직접
그려서 원본과 비교하고, 어긋나면 반지름을 조금 바꿔 다시 합니다. 그래도 안 되는 몇 글자(·, ®, 『』 등
모서리가 거의 없는 기호)는 원본 모양을 씁니다.

```
pip install fonttools skia-pathops numpy pillow
python build.py --style=Bold --sample
python build.py --style=Black --sample
python build.py --style=Outline --sample
python build.py --style=BoldItalic --sample
python build.py --style=BlackItalic --sample
```

결과는 `dist/`에 나옵니다. 한 굵기에 1~2분 걸립니다.

## 글자 살펴보기

```
python review.py            # dist/review-Bold.html (--style=Black 등도 됨)
```

받침 있는 글자 10,773자를 첫소리별로 늘어놓은 페이지입니다. 이상한 글자를 누르면
표시되고, "표시한 글자 복사"로 모아서 알려 줄 수 있습니다. 표시는 브라우저에 남습니다.

## 사용 허가

SIL Open Font License 1.1(`OFL.txt`, SUIT의 원래 허가는 `source/SUIT-LICENSE.txt`).
누구나 무료로 쓰고, 고치고, 프로그램에 넣어 배포할 수 있습니다.
