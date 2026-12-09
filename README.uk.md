<p align="center"><img src="crates/app/assets/brand/arke.svg" width="96" alt="Логотип Arke"></p>
<h1 align="center">Arke</h1>
<p align="center"><b>Файловий менеджер для Windows, який не зависає.</b><br>Рендеринг на GPU, написаний на Rust, один компактний EXE-файл.</p>
<p align="center">
  <a href="https://github.com/Koimsurai/Arke/releases"><img src="https://img.shields.io/github/v/release/Koimsurai/Arke?label=version&color=c2410c" alt="Останній випуск"></a>
  <a href="https://github.com/Koimsurai/Arke/stargazers"><img src="https://img.shields.io/github/stars/Koimsurai/Arke?style=flat&label=stars&color=c2410c" alt="Зірки GitHub"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-c2410c" alt="Windows 10 і 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-c2410c" alt="AGPL-3.0"></a>
</p>
<p align="center"><a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.ru.md">Русский</a> · <a href="README.fr.md">Français</a> · <a href="README.ko.md">한국어</a> · <b>Українська</b></p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/assets/hero-dark.webp">
  <img src=".github/assets/hero.webp" alt="Папка в Arke з панеллю попереднього перегляду та контекстним меню">
</picture>

> [!NOTE]
> Українська локалізація в цій копії — неофіційні зміни до Arke 0.12.1. Офіційні випуски за посиланнями нижче можуть ще не містити української мови.

## Завантаження

| | x64 | ARM64 |
| --- | --- | --- |
| **Інсталятор** | [arke-setup.exe](https://github.com/Koimsurai/Arke/releases/latest/download/arke-setup.exe) | [arke-arm64-setup.exe](https://github.com/Koimsurai/Arke/releases/latest/download/arke-arm64-setup.exe) |
| **Портативна версія** | [arke.exe](https://github.com/Koimsurai/Arke/releases/latest/download/arke.exe) | [arke-arm64.exe](https://github.com/Koimsurai/Arke/releases/latest/download/arke-arm64.exe) |

[Усі випуски](https://github.com/Koimsurai/Arke/releases) · [Scoop](#встановлення)

> [!IMPORTANT]
> Офіційна Arke публікується лише в [GitHub Releases](https://github.com/Koimsurai/Arke/releases) і через [репозиторій Scoop](https://github.com/Koimsurai/scoop-bucket). Інші сайти завантаження, зокрема `arke-explorer.com`, не належать автору, а їхні файли не відповідають офіційним випускам. Кожен випуск містить контрольні суми SHA-256. Під час першого запуску Arke не запитує прав адміністратора.

## Чому Arke

- **Залишається чутливою до дій користувача.** Зчитування списку, сортування, ескізи, пошук та операції з файлами виконуються поза потоком інтерфейсу. Недоступний мережевий ресурс або папка зі 100 000 файлів не заважають прокручувати список, вводити текст чи перемикати вкладки.
- **Миттєвий пошук.** Arke підтримує актуальний індекс імен файлів на локальних дисках.
- **Робота з багатьма папками.** Вкладки на вертикальній бічній панелі, робочі області, дві панелі із синхронною навігацією та порівнянням вмісту.
- **Безпечна інтеграція із системою.** Нічого у Windows не змінюється без вашого дозволу ([що може змінюватися та як це скасувати](docs/system-changes.md)). Розширення оболонки інших програм працюють в окремому процесі.

Якщо Arke корисна для вас, ⭐ на GitHub допоможе іншим знайти її.

## Можливості

<table>
  <tr>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/layout-editor-dark.webp"><img src=".github/assets/layout-editor.webp" alt="Редактор компонування"></picture><br><b>Редактор компонування</b><br>Перетягуйте кнопки панелі команд та розділи бічної панелі безпосередньо у вікні. Приховуйте непотрібне.</td>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/photos-dark.webp"><img src=".github/assets/photos.webp" alt="Перегляд фотографій"></picture><br><b>Перегляд фотографій</b><br>Зображення без обрізання зі збереженням пропорцій та хронологією за місяцями й роками.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/split-view-dark.webp"><img src=".github/assets/split-view.webp" alt="Дві панелі"></picture><br><b>Розділений вигляд</b><br>Дві панелі в одній вкладці із синхронною навігацією або порівнянням вмісту.</td>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/quick-look-dark.webp"><img src=".github/assets/quick-look.webp" alt="Швидкий перегляд"></picture><br><b>Швидкий перегляд</b><br>Пробіл відкриває зображення, RAW, PDF, Office, Markdown, код, архіви, відео й аудіо.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/context-menu-dark.webp"><img src=".github/assets/context-menu.webp" alt="Контекстне меню"></picture><br><b>Швидке контекстне меню</b><br>Власне меню Arke, а повне меню Windows доступне одним клацанням.</td>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/themes-dark.webp"><img src=".github/assets/themes.webp" alt="Теми оформлення"></picture><br><b>Ваші кольори</b><br>Світла, темна та темно-сіра теми, кольори акценту, відтінок або зображення тла.</td>
  </tr>
</table>

- **Пошук:** під час введення, у папці або на всьому комп’ютері, з фільтрами за типом, розміром і датою, а також у вмісті файлів ([синтаксис пошуку](docs/search.md)).
- **Файли:** черга з можливістю призупинення, скасування й повторення дій, пакетне перейменування та полиця для збирання файлів.
- **Розташування:** мережеві ресурси зі швидкою реакцією на недоступність, стан OneDrive, телефони, SFTP і WebDAV (експериментальні), архіви ZIP, 7z, TAR і RAR.
- **Windows:** за бажанням відкриває папки замість Провідника; доступна інтеграція зі сценаріями та програмами запуску ([інтеграція](docs/integration.md)).
- **Клавіатура та екранні читачі:** усе доступне з клавіатури, кожне сполучення можна змінити ([посібник](docs/keyboard.md)); перевірено з NVDA.

[Усі можливості](docs/features.md) · [Журнал змін](CHANGELOG.md)

## Продуктивність

<p align="center"><img src=".github/assets/responsive.gif" alt="Робота Arke з папкою зі 100 000 файлів"></p>

| Операція | Arke | Для порівняння |
| --- | --- | --- |
| Створити індекс диска з приблизно 4 млн файлів | близько 10 с, близько 130 МБ пам’яті після цього | Everything 1.4.1: 21 с, близько 400 МБ |
| Знайти один файл на C: | результати під час введення | Files 4.3: близько 26 с; Провідник: немає результату за 30 с* |
| Відкрити папку зі 100 000 файлів | близько 0,7 с, 128 МБ | File Pilot 0.8.5: 1,0–1,4 с, 563 МБ; Провідник: 2–3 с |
| Перемістити 20 000 файлів (2,48 ГБ) до Кошика | 0,2 с | Провідник: 47,3 с |

\* За межами папок, які індексує Windows Search; у них Провідник набагато швидший.
[Методика вимірювань автора](docs/benchmarks.md).

## Встановлення

Обидва офіційні варіанти містять однакову Arke з однаковими можливостями й оновленнями:

- **Інсталятор:** додає Arke в меню «Пуск» і Налаштування › Програми для вашого облікового запису без прав адміністратора або для всіх користувачів.
- **Портативна версія:** один EXE-файл, який можна запустити з будь-якої папки. Налаштування › Про програму й оновлення › **Видалення Arke з цього ПК** видаляє програму.

Через [Scoop](https://scoop.sh), який підтримує офіційну версію актуальною:

```powershell
scoop bucket add arke https://github.com/Koimsurai/scoop-bucket
scoop install arke/arke
```

Офіційна Arke перевіряє GitHub приблизно щогодини та встановлює лише файли, підписані власним ключем. EXE-файли не мають цифрового підпису Windows, тому SmartScreen може запитати підтвердження.

Для локальної української збірки використовуйте інструкцію в архіві. Офіційний Scoop не встановлює цей неофіційний переклад.

## Поширені запитання

<details><summary><b>Чи впливає AGPL на звичайне використання вдома або на роботі?</b></summary>

Ні. Ліцензія додає зобов’язання під час розповсюдження зміненої Arke (або надання її через мережу). Звичайне використання, зокрема в організації, не накладає таких зобов’язань.
</details>

<details><summary><b>Що змінюється в системі та як видалити програму?</b></summary>

Нічого без вашого дозволу. Інсталятор, необов’язкова служба пошуку та параметр «Відкривати папки в Arke» записують дані до реєстру; кожну зміну можна скасувати. [Перелік змін](docs/system-changes.md). Налаштування › Про програму й оновлення › **Видалення Arke з цього ПК** видаляє все.
</details>

<details><summary><b>Чому SmartScreen або антивірус попереджає про Arke?</b></summary>

EXE-файли не мають цифрового підпису Windows, а новий файл ще не має репутації SmartScreen. Офіційні випуски мають контрольні суми SHA-256 і перевірку VirusTotal. Команда `gh attestation verify arke-<version>.exe -R Koimsurai/Arke` перевіряє походження офіційного файлу. Також можна зібрати програму з вихідного коду. Для власної збірки ця атестація офіційного GitHub не застосовується.

Якщо антивірус зупинить нову версію після оновлення, Arke відновить попередню й повідомить про це. Перевіряйте походження файлів перед тим, як дозволяти запуск.
</details>

<details><summary><b>Чи буде версія для Linux або macOS?</b></summary>

Поки ні. `crates/core` переважно незалежний від платформи, але індекс MFT та інтеграція оболонки залежать від Windows. Опишіть свої потреби в GitHub Issues.
</details>

## Чого Arke не робитиме

[Причини й альтернативи](docs/what-arke-wont-do.md).

- Вбудовані плагіни: інші програми працюють через [API інтеграції](docs/integration.md).
- Вбудовування коду в інші програми, зокрема заміна діалогів відкриття й збереження.
- Самостійний запуск із правами адміністратора: дозвіл запитує лише конкретна операція.
- Спеціальна підтримка окремої програми.
- Мережевий доступ без вашого запиту або телеметрія.
- Веббраузер усередині Arke.
- Параметр для кожної переваги або будь-що, що уповільнює Arke.
- Приймання Pull Requests до приблизно версії 1.0.

## Зворотний зв’язок

**Налаштування › Про програму й оновлення › Повідомити про проблему** формує звіт з версією, основними параметрами й останніми рядками журналу, приховуючи імена облікового запису, комп’ютера, серверів і файлів. Якщо Arke не запускається, журнал міститься в `%LOCALAPPDATA%\Arke\arke.log`. Ідеї та виправлення формулювань можна надсилати через [GitHub Issues](https://github.com/Koimsurai/Arke/issues).

## Збирання з вихідного коду

Потрібні Windows 10 або 11, інструменти збирання MSVC та rustup. Версію Rust зафіксовано в `rust-toolchain.toml`.

```powershell
cargo arke
cargo nextest run --locked --workspace
```

[Правила розробки](CONTRIBUTING.md) та [архітектура коду](docs/architecture.md).

## Конфіденційність

Arke не збирає та не надсилає дані про вас або ваші файли. Вона використовує мережу лише для перевірки й завантаження нових версій із GitHub (це можна вимкнути) та доступу до мережевих розташувань, які ви відкриваєте самі ([подробиці](docs/system-changes.md#network-access)).

## Подяки

Arke побудована на [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui), бібліотеці інтерфейсу редактора Zed. Синтаксис пошуку наслідує [Everything](https://www.voidtools.com/), вигляд багато в чому натхнений [Files](https://files.community/), а бічна панель вкладок — браузером Arc. Подяка спільноті [LINUX DO](https://linux.do).

Arke згадано у [технологічному дайджесті Ruan Yifeng №420](https://www.ruanyifeng.com/blog/2026/11/weekly-issue-420.html), у списках [awesome-rust](https://github.com/rust-unofficial/awesome-rust), [awesome-gpui](https://github.com/zed-industries/awesome-gpui) та на [AlternativeTo](https://alternativeto.net/software/arke/about/).

Назва походить із грецької міфології: Арке — сестра-близнючка Іриди; обидві були крилатими посланницями.

## Ліцензія

[AGPL-3.0](LICENSE). Повідомлення щодо сторонніх матеріалів — у [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md), тексти ліцензій залежностей — у [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).
