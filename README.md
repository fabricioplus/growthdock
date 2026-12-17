<p align="center">
  <img src="src-tauri/icons/128x128.png" width="88" height="88" alt="">
</p>

<h1 align="center">GrowthDock</h1>

<p align="center">
  <strong>Un dock de código abierto para Windows 10 y 11.</strong><br>
  Tus aplicaciones, ventanas y métricas del equipo en una barra flotante hecha con Rust y Tauri.
</p>

<p align="center">
  <a href="https://github.com/fabricioplus/growthdock/releases/latest"><img alt="Última versión" src="https://img.shields.io/github/v/release/fabricioplus/growthdock?label=versi%C3%B3n&amp;color=0e9488"></a>
  <a href="https://github.com/fabricioplus/growthdock/actions/workflows/windows.yml"><img alt="Pruebas en Windows" src="https://github.com/fabricioplus/growthdock/actions/workflows/windows.yml/badge.svg?branch=main"></a>
  <a href="LICENSE"><img alt="Licencia GPL 3.0" src="https://img.shields.io/badge/licencia-GPL--3.0-6366cd"></a>
</p>

<p align="center">
  <a href="https://github.com/fabricioplus/growthdock/releases/download/v0.1.0/GrowthDock_0.1.0_x64-setup.exe"><strong>Descargar para Windows x64</strong></a> ·
  <a href="https://fabricioplus.github.io/growthdock/">Ver los temas</a> ·
  <a href="docs/guia.md">Guía de uso</a> ·
  <a href="https://github.com/fabricioplus/growthdock/releases/tag/v0.1.0">Notas de la versión</a>
</p>

[![GrowthDock con tres ventanas de Visual Studio Code agrupadas, accesos fijados e indicadores de uso](docs/assets/obsidian.png)](https://fabricioplus.github.io/growthdock/)

<p align="center"><sub>Tema Obsidian Glass · Vista previa con datos simulados</sub></p>

## Por qué nació GrowthDock

GrowthDock nació como una alternativa gratuita y de código abierto a **Nexus Dock**, **RocketDock** y el **Dock de macOS** para quienes usan Windows. Si tienes tres proyectos abiertos en el mismo editor, puedes elegir el que quieres por su nombre desde el propio dock.

Pasa el puntero por un icono para ver sus ventanas. Elige una por el título o haz clic varias veces para recorrerlas. Puedes dejar la barra de tareas de Windows visible mientras pruebas dónde te resulta más cómodo colocar el dock.

## Instalar en Windows

1. Descarga [`GrowthDock_0.1.0_x64-setup.exe`](https://github.com/fabricioplus/growthdock/releases/download/v0.1.0/GrowthDock_0.1.0_x64-setup.exe) para **Windows 10 u 11 de 64 bits (x64)**.
2. Si ya usas GrowthDock, sal de la aplicación desde la bandeja del sistema. Ejecuta el instalador y sigue los pasos para tu usuario de Windows. La aplicación necesita Microsoft Edge WebView2 Runtime.
3. Abre GrowthDock, arrastra una aplicación o carpeta al dock y entra en **Ajustes de GrowthDock** para elegir el borde y el tema.

<details>
<summary>Comprobar el instalador con SHA-256</summary>

La versión 0.1.0 se distribuye sin firma digital. Abre PowerShell en la carpeta de descarga y ejecuta el siguiente comando.

```powershell
Get-FileHash .\GrowthDock_0.1.0_x64-setup.exe -Algorithm SHA256
```

Compara el resultado con la huella publicada para esta versión. Si difiere, descarta el archivo.

```text
046bba4f241610a8d981e2497814b92cea6cbac622bb4f8d87d84fce49b46115
```

</details>

## Qué puedes hacer

| En el dock | Cómo usarlo |
| --- | --- |
| **Accesos directos** | Fija aplicaciones, carpetas y enlaces. Arrastra los iconos para reordenarlos. |
| **Ventanas agrupadas** | Elige una sesión de Antigravity, Windsurf u otra aplicación sin perder de vista las demás. |
| **Seis temas** | Coloca el dock en cualquiera de los cuatro bordes. Ajusta la ampliación, los reflejos, la transparencia y el tamaño de los iconos. |
| **Estado del equipo** | Consulta CPU, RAM, GPU, discos, reloj, clima y plan de energía. Las métricas disponibles dependen de tu equipo. |
| **Servidores locales** | Identifica los puertos en uso, abre una URL local o detén su proceso. Comprueba el PID antes de detenerlo. |
| **Uso de IA** | Consulta el consumo y los próximos reinicios de Codex, Claude Code y Gemini según los datos que facilite cada herramienta. |

<details>
<summary>Ver el monitor de IA con datos de ejemplo</summary>

![Monitor de GrowthDock con las ventanas de consumo de Codex, Claude Code y Gemini](docs/assets/monitor.png)

El seguimiento local se inicia de forma predeterminada. Puedes pausarlo por proveedor. Las integraciones que modifican la configuración de Claude Code o Gemini requieren confirmación. Reiniciar un contador local no cambia el límite de la cuenta.

</details>

## Preguntas frecuentes

**¿Cómo recupero la barra de tareas?**

En la bandeja del sistema, abre el menú de GrowthDock y selecciona **Restaurar barra de Windows (Emergencia)**.

**¿Dónde se guardan mis ajustes?**

En `%APPDATA%\GrowthDock\`. La clave opcional de Meteum se guarda en texto claro en `config.json`. Consulta [qué datos se leen y qué servicios se contactan](docs/guia.md#almacenamiento-y-red) antes de compartir diagnósticos.

**¿Puedo probarlo sin instalarlo?**

Sí. La [vista previa local](CONTRIBUTING.md#vista-previa-con-datos-simulados) permite explorar la interfaz con datos de ejemplo. Para controlar ventanas reales necesitas la aplicación de Windows.

## Desarrollo y comunidad

El núcleo usa **Rust y Tauri 2**. La interfaz está escrita en HTML, CSS y JavaScript. Con Rust estable, MSVC, Windows SDK y WebView2 instalados, puedes iniciar el proyecto desde PowerShell.

```powershell
git clone https://github.com/fabricioplus/growthdock.git
cd growthdock
cargo run --locked --bin growthdock
```

Consulta la [guía para contribuir](CONTRIBUTING.md) para compilar el instalador, ejecutar las pruebas y localizar cada módulo. Si algo falla, [abre una incidencia](https://github.com/fabricioplus/growthdock/issues/new) con los pasos para reproducirlo.

## Créditos y licencia

Mantenido por [@fabricioplus](https://github.com/fabricioplus). GrowthDock se distribuye bajo [GNU GPL v3.0](LICENSE). Se conserva el [aviso MIT original de GrowthDock Contributors](LICENSE-MIT).

Los catálogos de iconos de terceros mantienen sus propias licencias y atribuciones.

- [Dashboard Icons](https://github.com/homarr-labs/dashboard-icons)
- [selfh.st/icons](https://selfh.st/icons/)
- [Lobe Icons](https://github.com/lobehub/lobe-icons) (MIT)
- [Simple Icons](https://simpleicons.org/) (CC0)
- [HackerNoon Pixel Icon Library](https://github.com/hackernoon/pixel-icon-library) (CC BY 4.0)
