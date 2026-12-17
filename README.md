# max-monitor

<img src="packaging/max-monitor.svg" alt="max-monitor" width="96" align="right">

تسک‌منیجر و مانیتورینگ سیستم بومی لینوکس با هستهٔ `Rust` و رابط گرافیکی `Qt 6 / QML`، طراحی‌شده برای هماهنگی کامل با **GNOME** و **KDE Plasma** (تم تیره/روشن و رنگ تاکیدی از `xdg-desktop-portal`).

برنامه کاملاً محلی است: هیچ درخواست شبکه‌ای ارسال نمی‌کند، هیچ وابستگی به `CDN` ندارد و هرگز با دسترسی `root` اجرا نمی‌شود.

## قابلیت‌ها

فهرست کامل و به‌روز در [FEATURES.md](FEATURES.md) است. خلاصه:

- **داشبورد زندهٔ تب‌بندی‌شده:** `CPU` (کل، هر هسته، فرکانس، `RAPL`، `Load Average`، پروفایل انرژی)، حافظه (`RAM`/`Swap`/`ZRAM`/`PSI`)، `GPU` (`NVIDIA`/`AMD`/`Intel`)، دیسک و `S.M.A.R.T`، شبکه، باتری و سنسورها. هر بخش فقط وقتی باز باشد پایش می‌شود.
- **مدیریت پروسه‌ها:** نمای مسطح و درختی، گروه‌بندی برنامه‌های دسکتاپ با آیکون و نام واقعی از `.desktop` و بستن یکجای کل برنامه، فیلتر شرطی (`ram:>500MB`، `cpu:>10`، `state:zombie`)، میانبرهای `htop`/`btop` (`F5`، `F6`، `F9`، `/`)، سیگنال، فریز/ادامه، `Nice`، `CPU Affinity` و محدودسازی با `cgroups v2`.
- **بازرس پروسه و پورت‌های باز:** خط فرمان کامل، `PSS`، `Disk I/O`، فایل‌های باز، پورت‌ها و سوکت‌های هر پروسه؛ تب اختصاصی `Open Ports` با نگاشت پورت به پروسهٔ مالک.
- **سرویس‌ها و لاگ‌ها:** مدیریت `systemd` (کاربری و سیستمی) با `journalctl` زنده، لاگ‌های `System`/`Kernel`/`Boot`/`User`/`Auth` با فیلتر شدت، مدیریت `XDG Autostart` و تحلیل زمان بوت (`systemd-analyze`).
- **ابزارهای حرفه‌ای:** شکارچی جهش ناگهانی (`Spike Catcher`)، مدیریت کانتینرهای `Docker`/`Podman`، هشدار دسکتاپ در عبور از آستانه، پالت دستور (`Ctrl+K`)، پنجرهٔ شناور `Compact HUD`، عدد زنده روی آیکون `Tray`، صفحهٔ `About This PC` و خروجی گزارش عیب‌یابی (`Markdown` / `JSON`).

## معماری

| بخش | فناوری | نقش |
|-----|--------|-----|
| `core/` | Rust (edition 2021) | کتابخانهٔ `max-monitor-core` با `C ABI` و باینری `max-monitor-cli` — تنها محل خواندن `/proc`، `/sys`، سنسورها، `GPU` و محاسبهٔ نرخ‌ها |
| `ui/` | C++20 + Qt 6 (`Quick`, `QuickControls2`, `Widgets`, `DBus`, `Svg`) + QML | پنجرهٔ اصلی، پل ارتباطی با هسته (`MonitorBridge`) و تم تطبیقی (`ThemeBridge`) |
| `packaging/` | — | فایل `.desktop` و آیکون `SVG` برای یکپارچگی با دسکتاپ |

هستهٔ Rust به‌صورت کتابخانهٔ استاتیک (`core/target/release/libmax_monitor_core.a`) در بیلد `CMake` لینک می‌شود.

## پیش‌نیازها

- `rustc` و `cargo`
- `cmake` (≥ 3.22)، `ninja`، کامپایلر با پشتیبانی `C++20`
- `Qt 6`: روی دبیان/اوبونتو `qt6-base-dev`، `qt6-declarative-dev`، `qt6-svg-dev`، `qt6-tools-dev` و `libqt6dbus6`
- ابزارهای اختیاری زمان اجرا (در صورت نبود، برنامه بدون کرش با پیام وضعیت ادامه می‌دهد): `systemctl`، `journalctl`، `systemd-analyze`، `smartctl`، `nvidia-smi`، `docker` / `podman`

## ساخت و اجرا

```bash
# بیلد کامل هستهٔ Rust (release) و رابط Qt 6
make build

# اجرای تست‌های Rust و C++/Qt
make test

# اجرای برنامه
make run

# گزارش عیب‌یابی متنی از خط فرمان
make cli
# یا مستقیماً:
cargo run --manifest-path core/Cargo.toml --bin max-monitor-cli -- snapshot
cargo run --manifest-path core/Cargo.toml --bin max-monitor-cli -- json
```

`make check` استاندارد اسناد را با اسکریپت محلی `check-agents.sh` بررسی می‌کند.

### نصب روی دسکتاپ

```bash
./install.sh              # باینری، لانچر ~/.local/bin/max-monitor، فایل .desktop، آیکون و بازسازی کش KDE
./install.sh --uninstall  # حذف هر سه
```

لانچر به باینری داخل همین مخزن (`build/max-monitor`) اشاره می‌کند؛ پس از هر `make build` نیازی به نصب مجدد نیست. نصب دستی (بدون اسکریپت) هم به همین شکل است — فایل `.desktop` نام `max-monitor` را با `Icon=max-monitor` صدا می‌زند:

```bash
install -Dm755 build/max-monitor ~/.local/bin/max-monitor
install -Dm644 packaging/max-monitor.desktop ~/.local/share/applications/max-monitor.desktop
install -Dm644 packaging/max-monitor.svg ~/.local/share/icons/hicolor/scalable/apps/max-monitor.svg
update-desktop-database ~/.local/share/applications && kbuildsycoca6 --noincremental
```

## دسترسی و امنیت

- برنامه همیشه با دسترسی کاربر عادی اجرا می‌شود. کارهای نیازمند مجوز مدیر (مثل کنترل سرویس‌های سیستمی) فقط در لحظهٔ نیاز از مسیر `Polkit` / `pkexec` انجام می‌شوند.
- فراخوانی ابزارهای سیستمی فقط با آرگومان‌های مجزا و بدون `sh -c` است؛ `PID`، نام واحد `systemd` و نام کانتینرها پیش از ارسال اعتبارسنجی می‌شوند.
- قواعد کامل ضد‌رگرسیون در [security_guides.md](security_guides.md) است.

## ساختار مخزن

```text
core/       هستهٔ Rust: metrics، process، ports، gpu، history، logs، systemd، apps، containers، about، snapshot، ffi
ui/         برنامهٔ Qt 6 / QML: src/ (C++ و پل‌ها)، qml/pages و qml/components، tests/
packaging/  فایل .desktop و آیکون
docs زنده:  FEATURES.md (قابلیت‌ها)، features-log.md (تاریخ فازها)، security_guides.md (امنیت)، AGENTS.md (راهنمای توسعه)
```

## اسناد

- [FEATURES.md](FEATURES.md) — تنها مرجع قابلیت‌های محصول
- [features-log.md](features-log.md) — تاریخ‌نگار فازهای توسعه
- [security_guides.md](security_guides.md) — قواعد امنیتی
- [AGENTS.md](AGENTS.md) — راهنمای توسعه‌دهنده/عامل
