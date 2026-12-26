# SNOWSTRIKE

Все релизы выпускай только через GitHub Actions (`.github/workflows/release.yml`).
Для проверки без публикации используй `workflow_dispatch`. Для публикации
релиза запускай этот workflow тегом `v*`. На VPS устанавливай сервер из
артефакта Actions. Не включай локальные сборки и логи в коммиты.
