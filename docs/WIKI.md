# Документация и Wiki pg-ray

Методика по образцу [Sclerotix](https://github.com/kshakirov/Sclerotix/tree/main/doc) и его [Wiki-снимков](https://github.com/kshakirov/Sclerotix/tree/main/context/wiki), с сохранением уже принятого пути `docs/` в pg-ray.

## Что где хранится

| Артефакт | Каноническое место |
|---|---|
| Паспорт проекта и вход | README.md |
| Обзор архитектуры и потоков | docs/architecture_overview.md |
| Зафиксированные решения и причины | docs/adr/NNNN-*.md |
| Исследовательские гипотезы, определения | docs/pg-ray-edge-algebra-research.md и новые тематические документы по необходимости |
| Программа развития | docs/ROADMAP.md |
| Воспроизводимые эксперименты | docs/experiments/ (создавать с первым сохраняемым отчётом) и исполнительные Rust-тесты/сценарии |
| Действия, обсуждения, прогресс | GitHub Issues |
| Карта знаний, ссылки на актуальные документы | GitHub Wiki |
| Импортированные копии issues/wiki | context/issues/ и context/wiki/ (не редактировать как первоисточник) |

Не дублируем статьи и решения между Wiki и репозиторием. Wiki даёт понятный вход и навигацию; полная формализация и измерения живут в версионируемом коде/документах.

## Инженерный цикл

По принципу Sclerotix: модель → доступные доказательства/инварианты → проверка соответствия реализации → контрпримеры и регрессии. Для pg-ray добавляем SQL-эталон и измерение.

1. Теоретический тезис и ограниченная практическая задача.
2. Определение данных, операций и семантики; минимальный SQL-эталон.
3. Изолированный эксперимент и тесты (включая пустые, повторяющиеся и некорректные связи).
4. Снимок плана, среды и статистики, при необходимости фактическое исполнение.
5. Вывод и ограничения. Архитектурное решение — ADR; незавершённая гипотеза — research; работа — issue.
6. Ссылка на issue/commit/отчёт в карте Wiki. Программа эксперимента служит исполнимым конспектом. Не создавать отдельную бумагу без информационной необходимости.

## Начальная карта Wiki (готовый текст Home.md)

Ниже содержимое для публикации в отдельном GitHub Wiki-репозитории; не выдавать этот файл за уже опубликованную Wiki.

<!-- BEGIN WIKI HOME -->
# pg-ray — специализированные вычисления внутри PostgreSQL

**Цель:** исследуем алгебру типизированных рёбер и маршрутных вычислений над существующей моделью сущностей/атрибутов. PostgreSQL — хранилище и транзакционная среда, Rust/pgrx — специализированное исполнение.

## A. Edge Algebra & Ray Extension

- [Архитектура верхнего уровня](https://github.com/kshakirov/pg-ray/blob/dev/docs/architecture_overview.md)
- [Алгебра рёбер и векторная модель — исследовательский документ](https://github.com/kshakirov/pg-ray/blob/dev/docs/pg-ray-edge-algebra-research.md)
- [ADR 0002 — специализация](https://github.com/kshakirov/pg-ray/blob/dev/docs/adr/0002-specialized-edge-execution.md)

## B. PostgreSQL Observatory — Ray Extractor

- [Планировщик, статистика, стоимость и лабораторная программа](https://github.com/kshakirov/pg-ray/blob/dev/docs/ROADMAP.md)
- [ADR 0001 — физическая топология PostgreSQL](https://github.com/kshakirov/pg-ray/blob/dev/docs/adr/0001-physical-topology-and-workflow-graph.md)
- [Исходный код ray-extractor](https://github.com/kshakirov/pg-ray/tree/dev/modules/rust/ray-extractor)

## Инженерный процесс

- [ADR](https://github.com/kshakirov/pg-ray/tree/dev/docs/adr) — принятые решения.
- [Issues](https://github.com/kshakirov/pg-ray/issues) — текущая работа.
- [Методика документации и исследований](https://github.com/kshakirov/pg-ray/blob/dev/docs/WIKI.md).

**Текущий срез:** примитивное ребро AB, прямой и обратный поиск, SQL-эталон и измерение. Следом — композиция AB и BC. Инструменты исследования строятся попутно.
<!-- END WIKI HOME -->

## Публикация и поддержка

У Wiki свой Git-репозиторий: https://github.com/kshakirov/pg-ray.wiki.git.

Локальный агент с доступом владельца: клонировать Wiki, перенести текст между маркерами в Home.md (сохранив другие страницы), проверить ссылки, закоммитить и отправить. Обновить `context/wiki/` как снимок опубликованного состояния с URL и временем извлечения согласно `context/README.md`. Не переносить туда рабочие черновики или данные production.
