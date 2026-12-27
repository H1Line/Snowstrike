# Зеркало релизов Snowstrike

Отдельный проект Compose в `/opt/snowstrike-mirror` на VPS. Не входит в архив игрового сервера и не управляет матчами. Контейнер `sync` раз в пять минут проверяет последний стабильный релиз GitHub. Для работы нужны исходящие HTTPS-запросы к GitHub, токены и SSH-ключи не нужны.

Зеркалируются теги новее `v0.9.15` после успешного `release.yml`. Задание `Mirror <sha256>` проверяет опубликованный SHA256SUMS. Синхронизатор сверяет его хеш с именем задания через GitHub Actions API и проверяет каждый файл до переключения ссылки `latest`. Хранятся три последних скачанных версии. При ошибке загрузки остаётся доступна предыдущая. Запуск через `workflow_dispatch` не публикует файлы.

- Проверка HTTPS — `https://31.76.27.247:8443/health`.
- Манифест — `https://31.76.27.247:8443/releases/latest/download/Snowstrike-update.json`.
- Файл версии — `https://31.76.27.247:8443/releases/download/<тег>/<файл>`.

До первой синхронизации манифест возвращает HTTP 404. При подключении загрузчика скачивайте PCK по тегу из манифеста и проверяйте размер и SHA-256.

Для установки скопируйте в каталог зеркала `compose.yaml`, `nginx.conf` и файлы `Tools/update/{mirror.py,server_update.py}`. Nginx использует существующий сертификат Let's Encrypt для IP и перечитывает его каждые шесть часов. Продлением занимается действующий Certbot на VPS.

```sh
cd /opt/snowstrike-mirror
install -d -o 10002 -g 10002 -m 755 data
docker compose config -q
docker compose up -d --wait
docker compose ps
docker compose logs --tail 20 sync
```

После замены скриптов или конфигурации пересоздайте только контейнеры этого проекта командой `docker compose up -d --force-recreate --wait` из каталога зеркала.
