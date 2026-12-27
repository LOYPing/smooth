# Изменения

Текст под номером версии становится описанием релиза и тем, что программа показывает перед обновлением. Поэтому он написан для тех, кто пользуется Smooth: что они заметят, простыми словами.

## 0.6.1

### Новое

- В эту сборку вошло всё новое из Smooth 0.6.0: языки, кнопка рабочего стола, сочетания Win+N, Win+Ctrl+V и Ctrl+Esc, картинка свёрнутых окон в Alt+Tab и остальное из того выпуска.
- Свои правки остались: русский интерфейс, Яндекс, островок буфера, язык ввода, жест под островками, скрытие музыки на паузе и защита от чужих сочетаний с Alt.
- У новых пунктов 0.6.0 в параметрах стоит пометка «Новое»: языки, кнопка рабочего стола, Win+N, Win+Ctrl+V, игры и лимиты Claude из приложения.

### Лучше

- Официальное обновление по-прежнему не ставится поверх этой сборки.

## 0.5.4

### Новое

- Под островками можно быстро провести мышкой по нижнему краю, слева направо или справа налево, и все островки спрячутся. В параметрах панели это включается отдельно. Можно спрятать на время или пока снова не проведёшь, и выбрать, сколько ждать.

### Лучше

- Сочетания с Alt в других программах больше не открывают поиск Smooth и не забирают клавиатуру. Капсула с музыкой остаётся на месте.
- Если музыка не играет, её больше не видно ни в домашней панели, ни на капсуле.

## 0.5.3

### Новое

- На панели, рядом с часами, виден язык ввода. Нажатие открывает список установленных раскладок, и язык можно сменить.
- В параметрах у новых пунктов стоит пометка «Новое». Она снимается, когда пункт побывал на экране и страница закрыта.

### Лучше

- В параметрах больше нет полосы, которая при крупном размере шла через всю строку.

## 0.5.2

### Новое

- Иконки фоновых программ можно закрепить на панели.
- Если панель на каждом экране, на ней можно показывать только приложения с окном на этом экране.
- Панели могут открываться рядом с полосой, и островки тогда не сдвигаются.
- В превью плеера есть кнопки назад, пауза и дальше.
- Громкость каждой программы открывается стрелкой рядом с общей громкостью.
- Размер иконок на панели можно выбрать от 16 до 32.
- Средняя кнопка мыши может закрывать приложение. Это включается в настройках.
- Островок диска может показывать загрузку диска, а не свободное место.
- Акцент можно взять системный, как в Windows.

### Лучше

- Смена цвета или размера в настройках больше не откидывает страницу наверх.
- Меню фоновых иконок остаётся открытым, и панель больше не закрывает последние пункты.
- Программы вроде SourceTree больше не падают при старте, пока наша панель на месте системной.
- В интерфейсе остаётся русский язык и прежние правки этой сборки.

## 0.5.1

### Новое

- Интерфейс можно переключить на русский. Даты, склонения, погода и поиск тоже понимают русские слова.

### Лучше

- Шрифт следует русскому языку: кириллица рисуется системным шрифтом, длинные подписи на быстрых параметрах больше не обрезаются.
- При наведении увеличивается только та иконка на панели, на которую указывает курсор.
- Окно версии показывает свою версию и этот журнал, а не старый список с GitHub.
- Официальные обновления с GitHub выключены: они больше не проверяются и не ставятся поверх этой сборки.
- В номере версии видна пометка YW+Grok.
- В акцентах есть чистый красный #ff0000. Стекло и текст подстраиваются под него, как под остальные цвета.
- Капсула умеет следить за агентами Cursor: работа, непрочитанное и старые чаты редактора. Нажатие выводит Cursor вперёд. T3 Code, если он есть, работает как раньше.
- Буфер обмена можно открыть с отдельного островка на панели. Win+V работает как раньше.
- В буфере есть кнопка очистки и разделы: текст, изображения, файлы. Вкладка «Отложенное» с главной панели убрана.
- У панели два режима: полоса, как сейчас, и плавающая, где пустоты по бокам снова становятся рабочим столом. Окно буфера стало меньше.
- Музыкальный виджет снова обновляет трек и обложку после переключений. В буфере кнопки разделов шире по своим названиям.
- Капсулу, в том числе когда на ней агенты, можно перетащить между другими островками.
- Смена трека на капсуле и в виджете музыки проходит плавно: обложка и название сменяются вместе.
- В плавающем режиме клик проходит везде, кроме стекла островка. Если подвести курсор к краю экрана под островком, он съезжает и освобождает место, потом возвращается.
- Длинные подписи в настройках больше не обрезаются: они переносятся на вторую строку, а кнопки и переключатели остаются справа.
- Красная обводка выбора тоньше. Под курсором она сразу встаёт на строку, со стрелок переезжает быстрее.
- Миниатюра окна подстраивается под форму самого окна: пустых полей вокруг картинки больше нет.
- Картинка окна в превью появляется и пропадает вместе с панелью, без пустой паузы и резкого кадра.
- В поиске есть Яндекс. Запрос открывается в браузере по умолчанию, в новой вкладке.
- Слежение за агентами Cursor включается отдельно. Читаются только имя и состояние сессии, переписка не открывается и никуда не уходит.
- В меню приложения подсветка сразу стоит на пункте под курсором и не гаснет на разделителе.
- После «Очистить буфер» окно буфера закрывается, если в нём ничего не осталось.
- На вкладке уведомлений есть маленькая кнопка, которая очищает их сразу.
- Часы на главной панели стали чуть крупнее.
- При смене трека музыкальный виджет больше не пропадает целиком: меняются обложка, название и длительность.

## 0.6.0

### New

- Smooth speaks 16 languages: English, Czech, German, Spanish, French, Italian, Hungarian, Polish, Portuguese, Vietnamese, Turkish,
  Russian, Japanese, Korean, and Chinese in both ways of writing. It follows the language of Windows, or the one you choose under
  Settings → General.
- "Dentist tomorrow 3pm" works in all of them, and so does a timer. Smooth also understands the languages of the keyboards you have
  installed.
- A button in the corner shows the desktop, and a second click brings your windows back. Turn on "Show desktop" under Settings → Bar →
  Islands. It can be dragged along the bar like the others.
- Win and Alt+Tab can open Smooth in full-screen games too. They follow what you chose under Settings → Shortcuts.
- Win+N opens the notifications, Win+Ctrl+V the volume of each app, and Ctrl+Esc opens Start.
- The clipboard list has a button that clears everything you did not keep, and buttons to copy, keep and delete on the chosen row.
- The limits of Claude can come from the Claude app, without Claude Code. Choose it under Settings → AI limits.
- A click on the cover or the title of a song opens its player.
- Alt+Tab shows a picture of minimized windows.
- Your own events count down in the pill, not only those from calendar links.
- The list of Wi-Fi networks has a button to look again.
- Every download comes with a checksum and a proof that it was built from the public code.

### Better

- The settings stay open next to other windows, so you can look something up while you change them.
- Login codes from notifications are not written to the disk, unless you keep one. Those that older versions kept there are removed.
- Notifications are read only while something shows them, and only when there are new ones.
- The bars of the player follow the music, also when it is quiet or plays on another output.
- Live wallpapers keep moving while a panel is open.
- Panels leave the disks and the power settings alone until something shows them, so they open faster.
- Search finds names with more accents without typing them, and knows more kinds of web addresses.
- Chinese, Japanese and Korean text is drawn inside the field while you compose it.
- Removing Smooth leaves nothing behind that it added elsewhere.
- The language no longer depends on your region. With Windows in English, Smooth is in English.

### Fixed

- The Start menu of Windows should no longer open together with ours. That happened with games like Counter-Strike 2, on a busy PC, and
  next to PowerToys. If it still does for you, tell us in which game.
- Start opens only when Win was pressed alone, not after a longer shortcut.
- The taskbar of Windows hides also when Smooth starts before it. A restart of Explorer is no longer held up, and icons in the background
  come back after it.
- With space reserved for the bar, windows end where it begins again.
- The bar stays while the menu of an icon in the background is open. Their menus open next to them, and a double click reaches them.
- Notifications of Windows make their sound again.
- Smooth joins WPA3 and older WPA networks, and keeps a saved network when joining fails.
- The brightness of a laptop screen is right on battery, and quick settings notice the charger and waking up.
- Previews of windows come back after the graphics driver was reset.
- A window closed in Alt+Tab no longer leaves a gap, and a last row that is not full stands in the middle.
- "Draw on it" opens the picture in newer versions of the Snipping Tool.
- Space on a button no longer types a space into the search field as well.
- Cleared notifications stay cleared.
- The pill names only programs that really use the microphone.
- The limits of Codex come from the newest session of the account you use.
- Events that repeat once a quarter, every two weeks or on extra dates show on the right days.
- Login codes that look like a year are found, and telephone numbers are not taken for one.
- The calculator reads 5,000 as five thousand, and a price is no longer taken for a time.
- A copy of more than 500 files is kept whole.
- "Run as administrator" keeps what a shortcut hands to its program.
- Steam games are in Start once, not twice.

More than fifty people made this version. For the languages, thank you @AlexBrin, @ltwpzhg3794-cmyk, @NikolaJyun, @giorno3247, @nazunamoe,
@networkchannel, @pavelsiller, @ardakrt, @aquirozdev, @DeadforKen, @miguepaintball, @VitorAf0nso, @luh3o, @recn1, @23xjzjdfqif123175,
@Carpethuret and @Taekominami! For everything else, thank you @4i8, @9050nasser, @AakashMutum, @adityasinha-4real, @akashsaladi,
@benoitzelsmann, @BlackSoul1337, @CJKaufman, @cremedebacuri, @Danielxpj, @daviddimi, @demacrook, @DizaDesire, @dxrk666, @fransobral,
@GOLDSTEALTH, @Hasher95, @Incognito391, @Istiak-ahamed, @lemon079, @lunar-me, @mirpri, @MMETehrani, @Normolo, @p4c1f1cu5, @pyrosensei,
@RevKM, @rudycelekli, @saltlake002, @ssh-gaurav, @uqruu8, @vijaydotin, @vladimirdeynichenko, @VoolFI71, @webtools-dotcom, @X1nDi, @Xiasts,
@yrCodem, @yuvrajsarvaiya505-lgtm, @damian5602, @melkor2193 and @brnmadalena, and everyone who wrote down what went wrong!

## 0.5.0

### Новое

- Значки фоновых программ можно закрепить на панели. Это «Закрепить значки» в быстрых параметрах или «Параметры → Панель → Значки в трее».
- Если панель на каждом экране, на ней можно показывать только приложения с окном на этом экране. Это «Открытые приложения» в «Параметры → Панель».
- Панели могут открываться рядом с полосой, и островки тогда не сдвигаются. Включается в «Параметры → Панель → Панели рядом».
- В превью плеера есть кнопки назад, пауза и дальше. Они относятся только к этому плееру.
- Громкость каждой программы открывается стрелкой рядом с общей громкостью в быстрых параметрах.
- Размер иконок на панели можно выбрать от 16 до 32.
- Средняя кнопка мыши может закрывать приложение, а не открывать новое окно. Переключатель в «Параметры → Панель».
- Островок диска может показывать загрузку диска, а не свободное место.
- Акцент можно взять системный, как в Windows. Он же следует за программами с живыми обоями, когда они его задают.
- Можно менять яркость экрана с HDR.

### Лучше

- Поиск находит файлы на всех дисках, если Windows их индексирует.
- Новые программы появляются в Пуске за секунды, удалённые из него уходят.
- Нажатие на уведомление открывает то, о чём оно, если программа сказала, куда вести.
- Панель уступает место большему числу игр, не только играм Steam.
- Другая вкладка или другая страница параметров меняет только новое, остальное больше не мигает. Смена цвета или размера больше не возвращает к началу страницы.
- Значки в области уведомлений стали чёткими.
- На Windows 10 вместо стекла показывается картинка обоев, и значки там больше не пустые. Smooth по-прежнему сделан для Windows 11.

### Исправлено

- SourceTree и другие программы, которые рисуют ход работы на панели задач, больше не падают при старте.
- Меню фоновых значков остаётся открытым, и панель больше не закрывает последние пункты.
- Закреплённые профили Chrome и Brave имеют свой значок, открываются и держат окна при себе.
- Панель снова видна поверх развёрнутых окон, которые сами рисуют заголовок.
- Программы, которые затемняют экран или рисуют на нём, больше не убирают панель.
- Alt+Tab переходит к предыдущему окну, даже если указатель лежит над другим.
- Выключение панели на других экранах больше не роняет Smooth, если параметры открыты на одном из них.
- У ноутбука рядом с большим экраном снова меняется яркость, а экран, который нельзя затемнить, больше не затемняет соседний.
- События из других часовых поясов показываются в правильное время. События по будням не попадают на выходные, а у тех, где указана длительность, она есть.
- «timer 1.5h» идёт полтора часа, а не пятнадцать.
- Снимок экрана прилетает в капсулу один раз, а не два.
- Образец цвета остаётся на виду, пока его выбирают.

Большую часть этого сделали люди, которые присоединились после прошлой версии. Спасибо @yanexx01, @W4L0KI, @marotherwise, @ardakrt, @till-tus,
@AetherLapse, @usopp-sama, @VitorAf0nso, @desmonub, @juminai, @MihCWats, @samu-el, @Kukzze, @yrCodem, @uqruu8, @arex6240,
@Jnyananjan, @dlndaii, @n3vzery, @electr0x0 и всем, кто написал, что пошло не так.

## 0.4.1

### Исправлено

- Развёрнутые окна заканчиваются там, где начинается панель. Раньше место под панель не держалось, и она закрывала их край.
- У закреплённых программ вроде Steam и Proton VPN снова есть значок, и они открываются нажатием.
- Значки фоновых программ остаются в списке. Некоторые, например Proton VPN, через мгновение пропадали.
- Окна программ от администратора снова выходят вперёд, если нажать их на панели.
- Закреплённые держат тот же порядок, что на панели задач Windows, даже если часть программ уже открыта.
- Smooth больше не закрывается сразу после старта на некоторых версиях Windows, когда уведомлений несколько.
- Панель больше не ждёт ответа панели задач Windows. Из-за этого она могла зависнуть, особенно на старых сборках Windows 11.
- События, которые повторяются каждый месяц, показывают все свои даты. Понимаются и «второй вторник», и «последний рабочий день».

### Лучше

- Win+B переходит к значкам фоновых программ. Стрелки двигают выбор, Shift+F10 или клавиша меню открывают их меню.

Большая часть этого пришла от людей, которые нашли причину или прислали исправление. Спасибо @sakazux, @sh-ayu, @pyrosensei, @pabloescobar-reborn,
@sivasaiboggu и @MortezaFp!

## 0.4.0

### Новое

- Win+V открывает скопированное: тексты, ссылки, цвета, файлы и картинки, которые можно рассмотреть. Можно искать набором, Enter вставляет туда, где ты печатал. Нужное часто можно сохранить насовсем.
- Снимок экрана прилетает в капсулу и ждёт там несколько секунд. Его можно перетащить в чат или папку, навести для крупного вида и порисовать. Сам он уходит и остаётся в списке. Если видеть его не хочется, есть переключатель в «Параметры → Уведомления».
- Всё из списка можно перетащить в любую программу.

### Лучше

- Панель больше не выезжает поверх игры или видео на весь экран, когда указатель доходит до края.

## 0.3.1

### Лучше

- Программа, запущенная из Пуска, поиска или с панели, сразу получает клавиатуру. Раньше часто приходилось сначала щёлкнуть в неё, особенно в браузерах.

## 0.3.0

### Новое

- Меню приложения в Пуске и в поиске открывает папку его файла и удаляет программу после вопроса. У приложений из Магазина там же есть путь к их параметрам.
- Меню приложения на панели тоже открывает папку его файла.

### Лучше

- Меню поверх панели матовые, текст под ними больше не просвечивает.

## 0.2.0

Первая версия, которую можно скачать, и первая, которая умеет заменить себя следующей.

### Новое

- Smooth ищет новые версии. Капсула говорит, когда такая есть, нажатие показывает, что нового, ещё одно нажатие ставит её. Если новая версия не запускается, на место возвращается старая.
- Окно можно перенести, если вытащить его превью с панели, в том числе на другой экран.
- Агенты T3 Code могут сказать в капсуле, когда им нужен ответ. Это выключено, пока не включишь в уведомлениях.
- Приложения, найденные поиском, можно закрепить в Пуске.

### Лучше

- Alt+Tab раскладывает окна шире, чем выше, поэтому два или три стоят рядом.
- Спрятанная панель возвращается быстрее и раскрывается оттуда, где указатель.
- Лимиты ИИ занимают меньше места: маленькие кольца на панели, остальное после нажатия.
