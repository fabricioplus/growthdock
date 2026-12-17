<p align="center">
  <img src="src-tauri/icons/128x128.png" width="88" height="88" alt="">
</p>

<h1 align="center">GrowthDock</h1>

<p align="center">
  <strong>Un dock hecho en Rust y diseñado para ser ultrarrápido en Windows 10 y 11.</strong><br>
  Tus ventanas, los medidores de IA y la bandeja de Windows en dos filas. Gratis y de código abierto.
</p>

<p align="center">
  <a href="src-tauri/Cargo.toml"><img alt="Hecho en Rust" src="https://img.shields.io/badge/Rust-Tauri%202-243650?logo=rust&amp;logoColor=white"></a>
  <a href="https://github.com/fabricioplus/growthdock/releases/latest"><img alt="Última versión" src="https://img.shields.io/github/v/release/fabricioplus/growthdock?label=versi%C3%B3n&amp;color=0e9488"></a>
  <a href="https://github.com/fabricioplus/growthdock/actions/workflows/windows.yml"><img alt="Pruebas en Windows" src="https://github.com/fabricioplus/growthdock/actions/workflows/windows.yml/badge.svg?branch=main"></a>
  <a href="LICENSE"><img alt="Licencia GPL 3.0" src="https://img.shields.io/badge/licencia-GPL--3.0-6366cd"></a>
</p>

<p align="center">
  <a href="https://github.com/fabricioplus/growthdock/releases/download/v0.1.2/GrowthDock_0.1.2_x64-setup.exe"><strong>Descargar para Windows x64 · 1,6 MiB</strong></a> ·
  <a href="https://fabricioplus.github.io/growthdock/">Explorar el dock</a> ·
  <a href="docs/guia.md">Guía de uso</a> ·
  <a href="https://github.com/fabricioplus/growthdock/releases/tag/v0.1.2">Notas de la versión</a>
</p>

[![GrowthDock con tres ventanas de Visual Studio Code agrupadas, accesos fijados e indicadores de uso](docs/assets/obsidian.png)](https://fabricioplus.github.io/growthdock/)

<p align="center"><sub>Tema Obsidian Glass · Vista previa con datos simulados</sub></p>

## Por qué nació GrowthDock

GrowthDock nació como una alternativa gratuita y de código abierto a **Nexus Dock**, **RocketDock** y el **Dock de macOS** para quienes usan Windows. Si tienes tres proyectos abiertos en el mismo editor, pasa el puntero por su icono y elige la ventana por el título. Un clic en el icono te lleva a la siguiente sesión.

El **núcleo en Rust** usa las funciones nativas de Windows para activar ventanas y registrar atajos. Windows avisa a GrowthDock cuando pulsas la combinación elegida. La lectura de los botones adicionales con DirectInput solo se activa durante la detección o si tienes asignado uno de esos botones. La interfaz usa Tauri 2 y WebView2.

## La bandeja de Windows, debajo de tus aplicaciones

Los iconos que normalmente aparecen junto al reloj de Windows tienen una segunda fila en el dock. Abre una aplicación en segundo plano con un clic o usa el botón derecho para acceder a su menú cuando esté disponible. Desde esa fila también puedes abrir los ajustes de red, sonido y Bluetooth, consultar las notificaciones y mostrar el escritorio.

[![Dos filas de GrowthDock con accesos, indicadores de IA, datos del equipo, terminales, clima y bandeja del sistema](docs/assets/bandeja.png)](docs/assets/bandeja.png)

<p align="center"><sub>Ajustes → Indicadores → Bandeja · Vista previa con datos simulados</sub></p>

## Qué puedes hacer

| Función | Desde el dock |
| --- | --- |
| **Medidor de IA** | Alterna entre **Usado** y **Disponible** para Codex, Claude Code y Gemini. Consulta el próximo reinicio según los datos de cada herramienta. |
| **Datos del equipo** | Revisa CPU, RAM, GPU y espacio en disco. Elige qué unidades mostrar. Las métricas disponibles dependen del equipo. |
| **Terminales y puertos** | Fija Windows Terminal o PowerShell. Identifica el proceso que usa un puerto, abre o copia su URL local y comprueba el PID antes de detenerlo. |
| **Clima y energía** | Consulta la temperatura de tu ciudad, el reloj y el plan de energía activo. |
| **Ventanas agrupadas** | Cambia entre proyectos de Windsurf, Antigravity u otra aplicación sin abrir una ventana nueva. |
| **Temas e iconos** | Elige entre seis temas y cuatro bordes de pantalla. Los indicadores pueden seguir el estilo minimalista de los iconos o conservar su diseño original. |
| **Accesos rápidos** | Arrastra aplicaciones, carpetas y enlaces. Muestra el dock con una tecla, una combinación o un botón del ratón. |

### Monitor de IA

![Monitor con cuotas de ejemplo de Codex, Claude Code y Gemini y tiempos de reinicio](docs/assets/monitor.png)

La lectura local se inicia de forma predeterminada. Puedes pausarla por proveedor. Las [integraciones opcionales](docs/guia.md#datos-e-integraciones) que modifican la configuración de Claude Code o Gemini requieren confirmación. Reiniciar un contador local no cambia el límite de la cuenta.

### Asigna un botón sin saber su número

En **Ajustes → Atajos → Detectar botón**, presiona el botón que prefieras. Comprueba la selección y pulsa **Guardar cambios**. Puedes usar el clic central, los laterales y los botones 6 a 8 cuando el controlador los comunica a Windows.

<details>
<summary>Ver un ejemplo con el botón 7 y cómo configurar un botón de DPI</summary>

![Ejemplo de asignación del botón 7 en Ajustes](docs/assets/raton.png)

Si el botón solo cambia la sensibilidad del ratón, prueba a asignarle `F13` en el software del fabricante y vuelve a detectarlo. GrowthDock lo registrará como [atajo de teclado](docs/guia.md#mostrar-el-dock-con-el-teclado-o-el-ratón).

</details>

## Instalar en Windows

1. Descarga [`GrowthDock_0.1.2_x64-setup.exe`](https://github.com/fabricioplus/growthdock/releases/download/v0.1.2/GrowthDock_0.1.2_x64-setup.exe) para **Windows 10 u 11 de 64 bits (x64)**.
2. Si ya usas GrowthDock, sal de la aplicación desde la bandeja del sistema. Ejecuta el instalador y sigue los pasos para tu usuario de Windows. La aplicación necesita Microsoft Edge WebView2 Runtime.
3. Abre GrowthDock, arrastra una aplicación o carpeta al dock y entra en **Ajustes de GrowthDock** para elegir el borde y el tema.

<details>
<summary>Comprobar el instalador con SHA-256</summary>

La versión 0.1.2 se distribuye sin firma digital. Abre PowerShell en la carpeta de descarga y ejecuta el siguiente comando.

```powershell
Get-FileHash .\GrowthDock_0.1.2_x64-setup.exe -Algorithm SHA256
```

Compara el resultado con la huella publicada para esta versión. Si difiere, descarta el archivo.

```text
ee8c05be32651da026033ca9de6be49d89a99c9ca28df71d7c24623967ab3500
```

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
