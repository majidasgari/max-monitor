# تاریخ‌نگار توسعه (`features-log.md`)

## ۱۴۰۵/۰۹/۲۶ — پیاده‌سازی کامل فازهای ۱ تا ۴
- **اسکلت و انطباق اسلوب:** ایجاد [AGENTS.md](file:///data/Codes/max/max-monitor/AGENTS.md)، [FEATURES.md](file:///data/Codes/max/max-monitor/FEATURES.md)، [security_guides.md](file:///data/Codes/max/max-monitor/security_guides.md) و [Makefile](file:///data/Codes/max/max-monitor/Makefile) بدون هیچ وابستگی به تنظیمات سازمانی.
- **هستهٔ `Rust` (`max-monitor-core` و `max-monitor-cli`):** جمع‌آوری زندهٔ `CPU` (کل و هر هسته، فرکانس، `RAPL`)، `RAM/Swap/ZRAM/PSI`، `GPU` (`NVIDIA`, `AMD`, `Intel`)، دیسک و فایل‌سیستم‌ها، شبکه، باتری و سنسورهای `hwmon`.
- **مدیریت و بازرسی پروسه:** گروه‌بندی برنامه‌ها، تشخیص نشان `Flatpak`/`Snap`/`AppImage`/`Wine/Proton`، فیلتر شرطی، عملیات سیگنال/فریز/`Nice`/`CPU Affinity`/`cgroups v2`، بازرس فایل‌های باز و کلیدهای محیطی.
- **رابط `Qt 6 / QML` تطبیقی برای `GNOME` و `KDE`:** تشخیص خودکار میزکار و تم از `xdg-desktop-portal`، نمودارهای زندهٔ `Canvas`، تب سرویس‌های `systemd` + `journalctl` + `Boot Analyzer` + `XDG Autostart`، کانتینرهای `Docker/Podman`، شکارچی جهش (`Spike Catcher`)، پنجرهٔ شناور `Compact HUD`، آیکون نوار وظیفه، هشدار دسکتاپ، پالت دستور `Ctrl+K` و خروجی گزارش عیب‌یابی.
- **پورت‌های باز و نگاشت پروسه به پورت:** افزودن تب اختصاصی `Open Ports` برای نمایش تمام پورت‌های `TCP/UDP` به‌همراه نام و `PID` پروسهٔ مالک، دستور کامل و `cwd`، و نمایش پورت‌های باز هر پروسه در `Process Inspector`.
- **بهینه‌سازی مصرف `CPU` و تب‌بندی داشبورد:** حذف خواندن سراسری `smaps_rollup` از فهرست پروسه‌ها، کش کردن بررسی `nvidia-smi`، تبدیل داشبورد به تب‌های مجزا (`CPU`، `Memory`، `GPU`، `Storage`، `Network`، `Power & Sensors`) و محدود کردن پایش پس‌زمینه فقط به دماها و بخش فعال.
- **تنظیمات نمایش `Tray` و صفحهٔ `About This PC`:** افزودن انتخابگر متریک‌های `Tray` با ذخیره در `QSettings` و ایجاد صفحهٔ دسته‌بندی‌شدهٔ مشخصات سخت‌افزار و سیستم‌عامل.
- **نمای `Applications` و `Process Tree`:** افزودن تب مجزای `Applications` با استخراج نام و آیکون واقعی از `.desktop` و بستن یکجای برنامه، و افزودن نمای درختی `Process Tree` در تب `Processes`.
- **لاگ‌های سیستم (`KSystemLog`) و امکانات `htop`/`btop`:** افزودن تب `System Logs` برای مشاهدهٔ `journalctl` (`System/Kernel/Boot/User/Auth`) با فیلتر شدت، و افزودن نوار خلاصهٔ زنده، فیلترهای سریع، میانبرهای `F5/F6/F9//` و `PSS`/`Disk I/O` در بازرس پروسه.

