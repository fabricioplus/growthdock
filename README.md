<p align="center">
  <img src="src-tauri/icons/128x128.png" width="82" height="82" alt="">
</p>

<h1 align="center">GrowthDock</h1>

<p align="center">
  <strong>Un dock para Windows con núcleo en Rust y acceso rápido a tus proyectos.</strong><br>
  Cambia de ventana, identifica qué ocupa un puerto y consulta tu cuota de IA.<br>
  Desarrollado por <strong><a href="https://github.com/fabricioplus">Fabricio Sánchez</a></strong> en colaboración con <a href="https://growthlab.pe/">GrowthLab</a>.
</p>

<p align="center">
  <a href="src-tauri/Cargo.toml"><img alt="Hecho en Rust" src="https://img.shields.io/badge/Rust-Tauri%202-243650?logo=rust&amp;logoColor=white"></a>
  <a href="https://github.com/fabricioplus/growthdock/releases/latest"><img alt="Última versión" src="https://img.shields.io/github/v/release/fabricioplus/growthdock?label=versi%C3%B3n&amp;color=0e9488"></a>
  <a href="https://github.com/fabricioplus/growthdock/actions/workflows/windows.yml"><img alt="Pruebas en Windows" src="https://github.com/fabricioplus/growthdock/actions/workflows/windows.yml/badge.svg?branch=main"></a>
  <a href="https://ko-fi.com/L3Q421O7ZW"><img alt="Apoyar a Fabricio en Ko-fi" src="https://img.shields.io/badge/Ko--fi-Apoyar-cc4d5c?logo=kofi&amp;logoColor=white"></a>
  <a href="LICENSE"><img alt="Licencia GPL 3.0" src="https://img.shields.io/badge/licencia-GPL--3.0-6366cd"></a>
</p>

<p align="center">
  <a href="https://github.com/fabricioplus/growthdock/releases/download/v0.1.4/GrowthDock_0.1.4_x64-setup.exe"><strong>Descargar gratis para Windows x64 · 1,71 MiB</strong></a><br>
  <sub>Windows 10 y 11 · <a href="https://fabricioplus.github.io/growthdock/">Ver temas</a> · <a href="docs/guia.md">Guía de uso</a> · <a href="https://github.com/fabricioplus/growthdock/releases/tag/v0.1.4">Notas de la versión 0.1.4</a></sub>
</p>

<a href="https://fabricioplus.github.io/growthdock/">
  <picture>
    <source media="(prefers-color-scheme: light)" srcset="docs/assets/aero.png">
    <img src="docs/assets/obsidian.png" width="100%" alt="GrowthDock agrupa tres ventanas de Visual Studio Code junto a los medidores de IA, RAM, CPU y GPU">
  </picture>
</a>

<p align="center">
  <a href="#novedades-de-la-014">Novedades</a> ·
  <a href="#terminales-y-puertos">Terminales</a> ·
  <a href="#monitor-de-ia">Monitor de IA</a> ·
  <a href="#velocidad-y-consumo">Rendimiento</a> ·
  <a href="#comparativa-de-velocidad">Comparativa</a> ·
  <a href="#instalar-en-windows">Instalación</a>
</p>

GrowthDock nació como alternativa gratuita y de código abierto a **Nexus Dock**, **RocketDock** y el **Dock de macOS** para quienes desarrollan en Windows. ¿Tienes tres proyectos abiertos en Windsurf, Antigravity o VS Code? Pasa el cursor por el icono y elige la ventana por su título. También puedes recorrer las sesiones con clics sucesivos.

## Novedades de la 0.1.4

**Vuelve a tu editor sin esperar a que se retire el dock.** En **Ajustes → Ventanas**, decide qué ocurre cuando haces clic fuera de la barra.

| Modo | Cuándo se aparta el dock |
| --- | --- |
| **Inteligente** · predeterminado | Al completar dos clics fuera en un máximo de **1 segundo**. |
| **Inmediata** | Al soltar el botón principal después de **un clic** fuera. |
| **Clásica** | Los clics se ignoran. Puedes activar la ocultación al alejar el cursor. |

El temporizador funciona por separado. En los modos Inteligente e Inmediata, el gesto confirmado oculta el dock sin esperar el temporizador ni la animación de salida. Para recuperarlo, vuelve al borde del monitor. Si el cursor ya estaba allí, retíralo primero.

- **Ventanas y juegos.** El borde se calcula desde el monitor principal, incluso al iniciar con la barra de Windows oculta. Funciona sobre ventanas maximizadas y se suspende al detectar pantalla completa. Puedes invocar el dock con tu atajo.
- **Iconos y sesiones.** Arrastra los accesos o usa Tab y las flechas para ordenarlos. Bloquea su posición cuando termines. En listas largas de ventanas, el encabezado se mantiene visible al desplazarte.
- **Energía y paneles.** Los planes personalizados usan colores propios. Ajustes, Terminales y Energía conservan el tamaño de la ventana al abrirse para evitar saltos de diseño.
- **Inicio.** El dock puede preparar los iconos aunque otra aplicación tenga el foco. Si la carga tarda, puedes reintentar o salir.

<details>
<summary>Ver los tres modos en Ajustes → Ventanas</summary>

![Selector de modo, temporizador y bloqueo de iconos](docs/assets/ventanas.png)

[Guía de visibilidad y atajos](docs/guia.md#ocultar-el-dock-con-clics-o-al-alejar-el-cursor)

</details>

## Terminales y puertos

**¿Quién está usando `localhost:3000`?** Escribe `3000` en Terminales. En este ejemplo aparece **Next.js · GrowthDock**, iniciado desde Windsurf. La API local escucha en `3001` y tiene otro PID. Puedes abrir el sitio en el navegador o copiar su URL desde la misma fila.

<p align="center">
  <a href="docs/assets/terminales-compactas.png"><img src="docs/assets/terminales-compactas.png" width="760" alt="Panel compacto con Next.js en el puerto 3000, una API en 3001, Vite en 5173 y dos servicios de Windows"></a><br>
  <sub>Vista compacta · Un proceso por fila · Datos de demostración</sub>
</p>

- **Encuentra el proceso.** Filtra por puerto, proyecto, servicio o PID. El nombre del proyecto aparece cuando se puede identificar.
- **Revisa antes de detener.** Comprueba los procesos y puertos afectados. GrowthDock vuelve a verificar su identidad antes de solicitar el cierre.
- **Elige el alcance.** En la vista compacta, cada proceso ocupa una fila. Si escucha en varios puertos, puedes elegir cuál abrir. Incluir otros procesos relacionados requiere marcar la opción al confirmar.

[Guía de Terminales y servicios](docs/guia.md#terminales-y-servicios) · [Cómo se comprueban los procesos](src-tauri/src/port_groups.rs)

## Monitor de IA

**Antes de iniciar una tarea larga, mira qué cuota se renueva primero.** En el ejemplo, a Claude Code le queda un 32 % de la sesión y su límite se renueva en 1 h 47 min. Cambia entre **Usado** y **Disponible**, fija el panel o pausa la lectura de un proveedor.

<p align="center">
  <a href="docs/assets/medidores-ia.png"><img src="docs/assets/medidores-ia.png" width="760" alt="Monitor de IA con tres proveedores, porcentajes de uso, límites y cuenta atrás para el próximo reinicio"></a><br>
  <sub>Ejemplo con datos simulados. Los periodos y las cuotas dependen del proveedor y del plan.</sub>
</p>

| Herramienta | Qué puede leer GrowthDock |
| --- | --- |
| **Codex** | Lee los límites guardados en sesiones locales de Codex, sin abrir otra terminal. **Mostrar en la terminal** añade los límites de 5 horas y 7 días a la barra de Codex CLI cuando tu cuenta los comunica. |
| **Claude Code** | Porcentajes y reinicios que Claude Code comparte mediante `statusLine`. |
| **Antigravity** | Cuotas de los modelos Gemini desde la barra de Antigravity CLI, una consulta manual o un registro sin CLI. |
| **Gemini Chat** | Registro manual de los porcentajes de la página de límites de la cuenta personal. |
| **Gemini CLI** | Solicitudes registradas durante las últimas 24 horas mediante `AfterModel`. |

Abre **[Ajustes → Medidores IA](docs/assets/ajustes-ia.png)** y activa cada servicio por separado. Con cuatro o cinco medidores, la vista compacta usa dos columnas. Las integraciones de terminal se configuran con confirmación desde el monitor. La [guía de medidores](docs/guia.md#datos-e-integraciones) explica cómo interpretar las lecturas y retirar una integración.

## Velocidad y consumo

El [núcleo en Rust](src-tauri/src/shortcuts.rs) registra el atajo de teclado en Windows y espera a que el sistema le avise. Con el dock oculto y los paneles cerrados, la [interfaz](ui/js/dock.js) pausa la actualización del reloj y de los medidores de IA, además de las consultas periódicas de ventanas y sensores.

**Terminales preparó cinco filas en 2,7 ms de mediana** en cada una de tres series de 30 aperturas con GrowthDock 0.1.4. El percentil 95 estuvo entre 2,9 y 3,3 ms. La [prueba en Chromium](tests/medir-interfaz.py) usa puertos simulados y termina al calcular el diseño. Excluye la consulta a Windows y el pintado final.

La interfaz usa **Tauri 2 y WebView2**. Para evaluar el consumo hay que contar los procesos del navegador junto con el ejecutable. El [informe de rendimiento](docs/rendimiento.md) incluye el método, las tres series de la versión 0.1.4 y las mediciones históricas de RAM y CPU de la 0.1.3.

## Comparativa de velocidad

**¿Cuánto espera el dock antes de responder?** Esta tabla compara los tiempos programados al acercar o retirar el cursor. Las cifras de Nexus y RocketDock corresponden a los ejemplos de sus manuales. Cada aplicación permite cambiar parte de estos ajustes.

| Dock para Windows | Al llegar al borde | Al alejar el cursor | Fuente |
| --- | ---: | ---: | --- |
| **GrowthDock 0.1.4** | **≈48–72 ms** nominales | **300–8.000 ms** si se activa | [Controlador Rust](src-tauri/src/cursor_passthrough.rs) · [intervalo](src-tauri/src/shortcuts.rs) |
| **Winstep Nexus** | 300 ms | 500 ms | [Activación](https://winstep.net/help/Nx/screenshots/image_049.jpg) · [ocultación](https://winstep.net/help/Nx/screenshots/image_048.jpg) |
| **RocketDock** | 250 ms | 250 ms | [Ajustes de ejemplo](https://punklabs.com/content/projects/rocketdock/help/English/images/Snap12.jpg) |
| **Seelen UI** | 100 ms | 800 ms | [Valores del dock en el código fuente](https://github.com/eythaann/Seelen-UI/blob/0ab5e04213ee521cb08c307a61c988352da5ce79/libs/core/src/state/settings/mod.rs#L220-L239) |

GrowthDock pide tres lecturas consecutivas en el borde, con una espera de 24 ms por ciclo. Si necesitas despejar la pantalla al hacer clic, **Inmediata** añade **0 ms de espera programada** después de soltar el botón. El tiempo que tarde Windows en mostrar el cambio depende del equipo.

Estas cifras excluyen el dibujo y las animaciones. La [metodología](docs/rendimiento.md#prueba-de-velocidad-entre-docks) explica el cálculo y cómo comparar el arranque y la activación de ventanas en el mismo PC.

### Funciones para el escritorio

Si trabajas con varios servidores locales, GrowthDock reúne los accesos al editor, los procesos de cada puerto y las cuotas de IA en la misma barra.

| Función integrada | GrowthDock | [Winstep Nexus](https://www.winstep.net/nexus.asp) | [RocketDock](https://punklabs.com/rocketdock) |
| --- | --- | --- | --- |
| Accesos y ventanas | Sesiones por título y aplicación | Agrupación y filtros | Ventanas minimizadas y vistas previas |
| Bandeja del sistema | Segunda fila bajo las aplicaciones | Iconos individuales o agrupados | Sin documentar |
| Datos del equipo | CPU, RAM, GPU y discos | CPU, RAM y red | Sin documentar |
| Servidores locales | Puerto, proyecto, PID y acciones de cierre | Sin documentar | Sin documentar |
| Cuotas de IA | Codex, Claude Code, Antigravity, Gemini Chat y Gemini CLI | Sin documentar | Sin documentar |

*«Sin documentar» indica que la función integrada no figura en la ficha oficial consultada. La comparación excluye complementos de terceros.*

## La bandeja de Windows en una segunda fila

Deja tus proyectos en la fila principal. Debajo aparecen las aplicaciones que Windows mantiene junto al reloj. Haz clic para abrir una, usa el botón derecho para ver su menú cuando esté disponible o entra en los controles de red, sonido y Bluetooth.

[![GrowthDock con medidores de IA, sensores, terminales, clima y bandeja inferior](docs/assets/bandeja.png)](docs/assets/bandeja.png)

<p align="center"><sub>Ajustes → Indicadores → Bandeja · Vista previa con datos simulados</sub></p>

### Personaliza el escritorio

- Elige entre seis temas y coloca el dock en cualquiera de los cuatro bordes. Los indicadores pueden seguir el tema de iconos o conservar el estilo original.
- Consulta el clima y el plan de energía. Programa un aviso de descanso, el bloqueo de sesión o la suspensión.
- Oculta los iconos del escritorio sin mover los archivos. Si algo falla, activa el diagnóstico y revisa el informe antes de compartirlo.

### Asigna un botón sin saber su número

En **Ajustes → Atajos → Detectar botón**, presiona el botón que prefieras. Comprueba la selección y pulsa **Guardar cambios**. Puedes usar el clic central, los laterales y los botones 6 a 8 cuando el controlador los comunica a Windows.

<details>
<summary>Ver un ejemplo con el botón 7 y cómo configurar un botón de DPI</summary>

![Ejemplo de asignación del botón 7 en Ajustes](docs/assets/raton.png)

Si el botón solo cambia la sensibilidad del ratón, prueba a asignarle `F13` en el software del fabricante y vuelve a detectarlo. GrowthDock lo registrará como [atajo de teclado](docs/guia.md#mostrar-el-dock-con-el-teclado-o-el-ratón).

</details>

## Instalar en Windows

1. Descarga [`GrowthDock_0.1.4_x64-setup.exe`](https://github.com/fabricioplus/growthdock/releases/download/v0.1.4/GrowthDock_0.1.4_x64-setup.exe) para **Windows 10 u 11 de 64 bits (x64)**.
2. Si ya usas GrowthDock, sal de la aplicación desde la bandeja del sistema. Ejecuta el instalador y sigue los pasos para tu usuario de Windows. La aplicación necesita Microsoft Edge WebView2 Runtime.
3. Abre GrowthDock, arrastra una aplicación o carpeta al dock y entra en **Ajustes de GrowthDock** para elegir el borde y el tema.

<details>
<summary>Comprobar el instalador con SHA-256</summary>

La versión 0.1.4 se distribuye sin firma digital. Abre PowerShell en la carpeta de descarga y ejecuta el siguiente comando.

```powershell
Get-FileHash .\GrowthDock_0.1.4_x64-setup.exe -Algorithm SHA256
```

Compara el resultado con el [archivo SHA-256 de la versión 0.1.4](https://github.com/fabricioplus/growthdock/releases/download/v0.1.4/GrowthDock_0.1.4_x64-setup.exe.sha256). Si difiere, descarta el archivo.

```text
fc00edb8dda5626f4832bed86736ae723403631843403842cfb9612991a4a002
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

## Apoya a Fabricio Sánchez

**[Fabricio Sánchez · @fabricioplus](https://github.com/fabricioplus)** desarrolla GrowthDock en colaboración con [GrowthLab](https://growthlab.pe/). Si el dock te resulta útil, puedes apoyar el desarrollo, compartirlo o contarme qué mejorarías.

[![Invítame a un café en Ko-fi](https://img.shields.io/badge/Apoyar%20en%20Ko--fi-FF5E5B?style=for-the-badge&logo=kofi&logoColor=white)](https://ko-fi.com/L3Q421O7ZW)

**Sigue a Fabricio** en [GitHub](https://github.com/fabricioplus) · [LinkedIn](https://www.linkedin.com/in/fabricioplus/) · [TikTok y Facebook](https://direct.me/fabricioplus)

**GrowthLab** · [Sitio web](https://growthlab.pe/) · [Instagram](https://www.instagram.com/xgrowthlab/) · [Facebook](https://www.facebook.com/xgrowthlab) · [LinkedIn](https://www.linkedin.com/company/xgrowthlab/)

## Créditos y licencia

Mantenido por [@fabricioplus](https://github.com/fabricioplus). GrowthDock se distribuye bajo [GNU GPL v3.0](LICENSE). Se conserva el [aviso MIT original de GrowthDock Contributors](LICENSE-MIT).

Los catálogos de iconos de terceros mantienen sus propias licencias y atribuciones.

- [Dashboard Icons](https://github.com/homarr-labs/dashboard-icons)
- [selfh.st/icons](https://selfh.st/icons/)
- [Lobe Icons](https://github.com/lobehub/lobe-icons) (MIT)
- [Simple Icons](https://simpleicons.org/) (CC0)
- [HackerNoon Pixel Icon Library](https://github.com/hackernoon/pixel-icon-library) (CC BY 4.0)
