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
