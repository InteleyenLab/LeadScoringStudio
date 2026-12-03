# LeadScoringStudio

Motor Rust para priorizar oportunidades comerciales con reglas explícitas y memoria segura.

## Problema

Ventas necesita decidir qué leads atender primero sin depender de intuiciones inconsistentes.

## Implementación

- `src/main.rs`: modelo de score, prioridad y siguiente acción.
- Prueba integrada con `cargo test`.
- CLI ejecutable para revisar una clasificación de ejemplo.
- Sin dependencias externas.

## Uso

```bash
cargo test
cargo run
```

## Stack

Rust 2021 y Cargo.

> El modelo es demostrativo. En producción debe calibrarse con históricos de CRM, conversión y valor por cliente.