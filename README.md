# Nexora Dashboard - Terminal User Interface (TUI) para Monitoreo de Sistemas

Nexora Dashboard es una herramienta de monitoreo en tiempo real desarrollada en Rust utilizando la libreria Ratatui. Permite la visualizacion de metricas de hardware, analisis de red y gestion de logs mediante una interfaz de terminal interactiva y optimizada.

## Caracteristicas Tecnicas

- **Monitoreo de Hardware:** Lectura directa del kernel de Fedora mediante la libreria 'sysinfo'.
- **Visualizacion de Datos:** Graficas Sparkline para historico de CPU y medidores Gauge de carga instantanea.
- **Gestion de Estado:** Uso de estructuras VecDeque para un manejo eficiente de memoria ((1)$ en operaciones de refresco).
- **Interfaz Multitarea:** Sistema de pestañas (Tabs) para separar busqueda, hardware, red y registros de eventos.
- **Entrada Asincrona:** Captura de eventos de teclado mediante 'crossterm' con un ciclo de refresco de 150ms.

## Arquitectura de Software

El proyecto sigue el patron de diseño de 'Immediate Mode UI', donde la interfaz se dibuja en cada ciclo (tick) basandose en el estado actual de la aplicacion, garantizando que los datos mostrados siempre sean los mas recientes del sistema.

## Requisitos e Instalacion

- Sistema Operativo: Fedora Linux (Probado en Fedora 40/41).
- Lenguaje: Rust (Edicion 2021).
- Dependencias: Ratatui, Crossterm, Sysinfo.

Para ejecutar el proyecto localmente:

```bash
git clone https://github.com/Robles42/nexora_dashboard.git
cd nexora_dashboard
cargo run
```

## Autor
Carlos Santiago Sanchez Robles (Robles)
- GitHub: https://github.com/Robles42
- Correo: jestersoek85@gmail.com

---
Desarrollado en Mazatlan, Sinaloa, Mexico.
