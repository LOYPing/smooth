# Changes

What is under a version here becomes the text of its release, and what the program shows before it updates. So it is written for
those who use Smooth: what they will notice, in plain words.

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

## 0.4.1

### Fixed

- Maximized windows end where the bar begins. The space for the bar was not kept before, so it covered their edge.
- Pinned programs like Steam and Proton VPN have their icon back, and open with a click.
- Icons of programs in the background stay in the list. Some of them, Proton VPN for one, were gone after a moment.
- Windows of programs that run as administrator come back when you click them on the bar.
- Pins keep the order they have on the Windows taskbar, also when some of the programs are open already.
- Smooth no longer closes right after its start on some versions of Windows when there are a few notifications.
- The bar no longer waits for the Windows taskbar to answer. That could make it hang, most of all on older versions of Windows 11.
- Events that repeat every month show all their dates, and "the second Tuesday" or "the last working day" are understood.

### Better

- Win+B goes to the icons of programs in the background. The arrow keys move between them, and Shift+F10 or the menu key opens their
  menu.

Most of this comes from people who found the cause or sent the fix. Thank you @sakazux, @sh-ayu, @pyrosensei, @pabloescobar-reborn,
@sivasaiboggu and @MortezaFp!

## 0.4.0

### New

- Win+V opens what you copied: texts, links, colours, files, and pictures large enough to see. Type to search, and Enter puts it
  right where you were typing. What you need often can be kept for good.
- A screenshot flies into the pill and waits there for a few seconds. Drag it into a chat or a folder, or point at it for a closer
  look and draw on it. It goes away by itself and stays in the list. If you would rather not see it, there is a switch under
  *Settings → Notifications*.
- Everything in the list can be dragged out into any program.

### Better

- The bar no longer comes out over a game or a video in full screen when the pointer gets to the edge of the screen.

## 0.3.1

### Better

- A program started from Start, from search or from the bar has the keyboard at once. Before, you often had to click into it first,
  most of all with browsers.

## 0.3.0

### New

- The menu of an app in Start and in search opens the location of its file, and uninstalls it after a question. Apps from the Store
  also have a way to their settings there.
- The menu of an app on the bar opens the location of its file too.

### Better

- Menus over a panel are frosted, so that the text under them no longer shines through.

## 0.2.0

The first version to download, and the first that can replace itself with the next one.

### New

- Smooth looks for new versions. The pill says when there is one, a click shows what is new, and one more click brings it. If the
  new version does not start, the old one takes its place again.
- Windows can be moved by dragging their preview out of the bar, also to another screen.
- The agents of T3 Code can speak up in the pill when they need an answer. It is off until you switch it on under Notifications.
- Apps found by searching can be pinned to Start.

### Better

- Alt+Tab lays windows out wider than tall, so two or three of them are next to each other.
- A bar that hides comes back faster, and spreads out from where the pointer is.
- AI limits take less room: small rings on the bar, everything else after a click.
