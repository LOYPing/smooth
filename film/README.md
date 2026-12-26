# Фильм

Полминуты про Smooth и короткий немой цикл для верха страницы. Всё, что видно, рисует код: программа рисует свои виды (`smooth --render layers`), а `src/stage.py` кладёт их на стекло.

## Как собрать

Нужны Git Bash, Python с пакетами `numpy scipy pillow moderngl soundfile playwright`, ffmpeg, Edge и видеокарта.
Положи музыку в `film/audio/kv-pool.mp3`, затем:

```sh
cargo build --release
sh film/build.sh
```

Результат лежит в `film/out`, цикл также становится `docs/images/banner.webp`. Один кадр можно посмотреть за секунды:

```sh
python film/src/still.py a.png 960 2 1.0 b4.2 b17        # отдельные кадры; b4.2 это доля 4.2
python film/src/proxy.py a.mp4 1280 6 b16 b28 film/audio/master.wav
```

## Где что лежит

- `src/film.py`: кадры от первого до последнего. Время считается долями музыки, 129 в минуту.
- `src/stage.py`: камера, стекло, слова, свет и экспозиция. Движение берёт пружины из `crates/motion`.
- `src/silk.glsl`: обои.
- `src/sound.py`: щелчки и шорох, всё из шума и синусов. `src/music.py` режет музыку.
- `win/w.html`: выдуманные окна.

## Что поставлено

Виды настоящие, данные выдуманные. Камера, свет, цветное кольцо и то, как островки выходят из капсулы, принадлежат фильму. Окон, их владельцев и сообщений не существует.

## Музыка

"Pool" by KV | https://www.youtube.com/c/KVmusicprod
Royalty Free Music by https://www.free-stock-music.com/kv-pool.html
Creative Commons Attribution 4.0 International (CC BY 4.0), https://creativecommons.org/licenses/by/4.0/

Укорочено: такты 7–15, 30–33 и с 70 до конца. Указание автора должно ехать вместе с фильмом.
