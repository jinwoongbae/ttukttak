# 뚝딱체 (Ttukttak)

뚝딱 시리즈(뚝딱문서, 뚝딱 CAD …)가 함께 쓰는 글꼴입니다. 아이콘의 ㄸ 기호와 같은 규칙으로 그렸습니다. 굵기가 같은 둥근 막대와 고리만 씁니다.

| 굵기 | 획 굵기 | 쓰는 곳 |
|---|---|---|
| Bold | 106 / 1000 | 제목, 짧은 글 |
| Black | 150 / 1000 | 로고, 아이콘, 큰 제목 |
| Outline | Black의 테두리 24 / 1000 | 속이 빈 글씨: 포스터, 큰 제목 |

![Bold](dist/specimen-Bold.png)
![Black](dist/specimen-Black.png)
![Outline](dist/specimen-Outline.png)

## 들어 있는 글자

- 한글 완성형 11,172자 전체(U+AC00–D7A3)와 낱자 51자(ㄱ…ㅣ)
- 영문 대문자·소문자, 숫자, ASCII 문장 부호 전체
- 한글 글에 쓰는 부호: ‘ ’ “ ” … – — • ※ 「 」 『 』 〈 〉 《 》 、 。, 기호 ₩ € ° × ÷ ± ©, 전각 공백

## 만드는 방법

글자를 손으로 하나씩 그리지 않습니다. `build.py`에 자모의 획을 중심선으로 적어 두었습니다. 한글 한 글자는 모음 모양(오른쪽에 서는 모음, 아래에 눕는 모음, 둘 다)과 받침 유무에 따라 여덟 가지 배치 중 하나를 고릅니다. 배치가 자모마다 칸을 정하면, 자모가 획 굵기를 지킨 채 그 칸을 채웁니다. 겹친 획은 하나의 윤곽으로 합칩니다.

```
pip install fonttools skia-pathops pillow
python build.py --style=Bold --sample
python build.py --style=Black --sample
python build.py --style=Outline --sample
```

결과는 `dist/`에 나옵니다. 두 굵기를 다 만드는 데 몇 초면 됩니다.

## 아직 손볼 곳

- 받침이 아주 복잡한 글자(뷁, 쀍, 앓 등)는 작은 크기에서 획이 뭉칩니다. 특히 Black에서 그렇습니다.
- 받침 자리의 ㅎ은 고리가 작습니다.
- 글자 사이 간격 조정(커닝)이 없습니다.

## 사용 허가

SIL Open Font License 1.1(`OFL.txt`). 누구나 무료로 쓰고, 고치고, 프로그램에 넣어 배포할 수 있습니다.

## 글자 살펴보기

```
python review.py            # dist/review-Bold.html (--style=Black 등도 됨)
```

받침 있는 글자 10,773자를 첫소리별로 늘어놓은 페이지입니다. 이상한 글자를 누르면
표시되고, "표시한 글자 복사"로 모아서 알려 줄 수 있습니다. 표시는 브라우저에 남습니다.
