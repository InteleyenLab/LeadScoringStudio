# LeadScoringStudio

Motor Java para priorizar oportunidades comerciales con reglas explícitas.

## Problema

Ventas necesita decidir qué leads atender primero sin depender de intuiciones inconsistentes.

## Implementación

- `LeadScore`: modelo de score y prioridad.
- Reglas visibles para ajuste, interacción, presupuesto y urgencia.
- Siguiente acción sugerida para cada banda.
- `index.html`: demo visual del flujo.

## Uso

```bash
mvn compile exec:java
```

## Stack

Java 17 y Maven.

> El modelo es demostrativo. En producción debe calibrarse con históricos de CRM, conversión y valor por cliente.