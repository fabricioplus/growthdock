# Velocidad y consumo de GrowthDock

[Volver al README](../README.md) · [Prueba de interfaz](../tests/medir-interfaz.py) · [Contadores de Windows](../tests/medir-dock.ps1)

**GrowthDock 0.1.4 · 21 de diciembre de 2026 · Windows 11 x64, compilación 26300 · 20 procesadores lógicos**

Esta página distingue la espera configurada antes de iniciar una acción, el tiempo que tarda la interfaz en preparar datos de ejemplo y el consumo de una aplicación de escritorio. Cada cifra se refiere a una tarea concreta.

## Prueba de velocidad entre docks

### Tiempo programado antes de responder

| Dock | Mostrar al llegar al borde | Ocultar al retirar el cursor | Procedencia |
| --- | ---: | ---: | --- |
| GrowthDock 0.1.4 | ≈48–72 ms nominales | 300–8.000 ms | Tres muestras del borde. Temporizador opcional de 1.200 ms inicialmente. |
| Winstep Nexus | 300 ms | 500 ms | [Activación](https://winstep.net/help/Nx/screenshots/image_049.jpg) y [ocultación](https://winstep.net/help/Nx/screenshots/image_048.jpg) en el [manual de Nexus](https://winstep.net/help/Nx/nexus.htm). |
| RocketDock | 250 ms | 250 ms | Campo AutoHide Delay en la [captura de Behavior](https://punklabs.com/content/projects/rocketdock/help/English/images/Snap12.jpg) del [manual de RocketDock](https://punklabs.com/content/projects/rocketdock/help/English/index.html). |
| Seelen UI | 100 ms | 800 ms | Valores iniciales de SeelenWegSettings en el [código del dock](https://github.com/eythaann/Seelen-UI/blob/0ab5e04213ee521cb08c307a61c988352da5ce79/libs/core/src/state/settings/mod.rs#L220-L239). |

**Cómo leer la tabla.** Son parámetros y estimaciones de espera antes de iniciar la transición. Las capturas de Nexus y RocketDock son ejemplos configurables. En RocketDock, la casilla AutoHide de la captura está desactivada. En Seelen UI el modo inicial depende de la superposición de ventanas. En GrowthDock el temporizador viene desactivado y el modo de clics inicial es Inteligente.

**Borde de GrowthDock.** El [controlador de visibilidad](../src-tauri/src/cursor_passthrough.rs) necesita tres lecturas consecutivas en los últimos seis píxeles del monitor. En el ciclo normal hay hasta 24 ms de [espera por lectura](../src-tauri/src/shortcuts.rs). Si llegas justo antes de una muestra, faltan dos intervalos, unos 48 ms. Si llegas justo después, faltan casi tres, unos 72 ms. Es una estimación ideal para el escritorio estable. La planificación de Windows, el trabajo de cada ciclo y la salida de un juego pueden cambiar el tiempo real. La entrada visual usa una [transición de 320 ms](../ui/css/dock.css).

**Clic exterior.** Inmediata oculta al completar un clic. Inteligente acepta dos clics separados por un máximo de 1.000 ms. El [lector del botón principal](../src-tauri/src/mouse.rs) conserva las pulsaciones breves y el controlador solicita ocultar la ventana en el mismo ciclo del gesto confirmado. Hay **0 ms de espera añadida** en ambos modos. Esto no mide la latencia del dispositivo ni de la pantalla. La ocultación al alejar el cursor conserva su [temporizador configurable](../ui/index.html) y su propia animación.

**Límite de la comparación.** No se ejecutaron los cuatro productos bajo una carga común. Con estos datos no se puede establecer cuál arranca antes, activa una ventana más rápido o utiliza menos memoria. La [guía de Winstep](https://www.winstep.net/nexusfaq.asp) explica cómo la configuración puede afectar al rendimiento.

### Protocolo para comparar las mismas acciones

1. Usa el mismo equipo, monitor, escala, frecuencia y plan de energía. Ejecuta un solo dock a la vez. Para cronometrar el borde, activa la ocultación al alejar el cursor y mide por separado el primer fotograma visible y el final de la animación. Registra la versión de Windows y de cada dock.
2. Fija los mismos diez accesos. Desactiva la ocultación automática, las animaciones opcionales y los módulos adicionales. Registra cualquier efecto que no se pueda desactivar. Repite con los ajustes predeterminados en una serie aparte.
3. **Arranque.** Mide desde que se inicia el proceso hasta que el primer icono responde al puntero. Separa el primer inicio tras reiniciar Windows de las aperturas posteriores con caché.
4. **Activación.** Abre una sola ventana del Bloc de notas y minimízala. Mide desde el clic en su icono hasta que el Bloc de notas esté en primer plano y acepte entrada. Si el dock inicia otra instancia, cuenta el intento como fallido.
5. Graba los cuatro docks con el mismo método y frecuencia. A 120 fotogramas por segundo, cada fotograma cubre unos 8,33 ms. Multiplica la diferencia de fotogramas por 1000 y divídela entre la frecuencia.
6. Haz cinco rondas de calentamiento y 30 intentos por caso. Alterna el orden de los docks. Informa de fallos, mediana y percentil 95 (P95) de los intentos válidos. Para medir consumo, deja cada dock en el mismo estado y registra un minuto por separado.

## Apertura de Terminales

| Interfaz | Muestras | Mediana | P95 |
| --- | ---: | ---: | ---: |
| 0.1.4 · Serie 1 | 30 | 2,7 ms | 2,9 ms |
| 0.1.4 · Serie 2 | 30 | 2,7 ms | 3,3 ms |
| 0.1.4 · Serie 3 | 30 | 2,7 ms | 3,1 ms |

Se usó Chromium 149.0.7827.55 sin ventana, a 1280 × 820 píxeles y con el tema Obsidian Glass. Cada serie arrancó un navegador nuevo y descartó cinco aperturas iniciales. El cronómetro va desde el clic programático en Terminales hasta que el panel tiene la clase de apertura y el navegador calcula el tamaño de la quinta fila de la vista **Todos**. El P95 es el valor en la posición 29 de las 30 observaciones ordenadas.

El [ensayo](../tests/medir-interfaz.py) usa la interfaz del proyecto y los datos simulados de [bridge.js](../ui/js/bridge.js). Bloquea las peticiones externas. Excluye la enumeración de puertos en Windows, el redimensionamiento nativo de WebView2 y el pintado final. Esta medición solo sirve para comparar cambios en la propia interfaz.

Para repetir el ensayo desde la raíz del repositorio, usa un entorno de Python 3 con Playwright y Chromium. Las dos primeras órdenes instalan esas dependencias opcionales.

```powershell
python -m pip install playwright
python -m playwright install chromium
python tests/medir-interfaz.py
```

## Memoria y CPU de la aplicación de escritorio

**Serie histórica · 18 de diciembre de 2026 · versión de desarrollo 0.1.3**

Se observó una sesión real de la compilación local de Energía, identificada como 0.1.3. Era una prueba posterior al instalador público. El dock ya llevaba varios minutos abierto. Se conservó la configuración del usuario y no se controló la actividad del escritorio. Son dos observaciones de esa sesión, sin garantía de reposo ni de consumo en otros equipos.

| Serie | Duración | RAM privada del proceso principal¹ | RAM privada con WebView2¹ | CPU media del conjunto |
| --- | ---: | ---: | ---: | ---: |
| 1 | 60,20 s | 19,50 / 19,50 MiB | 356,79 / 357,93 MiB | 3,65 % |
| 2 | 60,34 s | 19,49 / 19,49 MiB | 355,81 / 357,43 MiB | 3,10 % |

¹ Mediana / P95 sobre 61 lecturas por serie. El conjunto incluye `growthdock.exe` y siete procesos descendientes de WebView2. No hay que sumar las columnas. La primera serie identificó los descendientes de forma recursiva. La segunda comprobó el mismo número de procesos a partir de los identificadores de padre e hijo.

En la segunda serie, `growthdock.exe` por sí solo promedió **0,14 % de CPU**. La mayor parte del consumo observado correspondió a WebView2. Microsoft documenta cómo [WebView2 reparte el trabajo entre varios procesos](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/process-model).

- **RAM privada.** Se usa el contador de Windows `Working Set - Private` en MiB (1 048 576 bytes). Es la [memoria privada residente](https://learn.microsoft.com/en-us/windows/win32/api/psapi/ns-psapi-process_memory_counters_ex2). Excluye las páginas compartidas y la memoria de vídeo.
- **CPU media.** Se suma el tiempo de procesador de los procesos incluidos y se divide por la duración y el número de procesadores lógicos. Así se expresa como porcentaje de la capacidad del equipo. [Definición de los contadores de proceso de Windows](https://learn.microsoft.com/en-us/windows/win32/perfctrs/collecting-performance-data).
- **Alcance.** El colector cuenta el ejecutable indicado y sus descendientes `msedgewebview2.exe`. Excluye las aplicaciones abiertas desde el dock y los demás procesos auxiliares. Si un producto usa otros ejecutables propios, hay que identificarlos y ajustar el alcance antes de comparar totales.

### Repetir las lecturas de Windows

El [colector de PowerShell](../tests/medir-dock.ps1) lee los contadores locales y devuelve un resumen JSON sin publicar datos. Usa Windows PowerShell 5.1 en un entorno que permita ejecutar scripts locales. Ejecuta únicamente la línea del dock que ya tengas abierto.

```powershell
.\tests\medir-dock.ps1 -Dock growthdock
.\tests\medir-dock.ps1 -Dock nexus
.\tests\medir-dock.ps1 -Dock rocketdock
```

El colector requiere una sola instancia del proceso elegido. Si los procesos cambian durante la medición, descarta la serie. Verifica el nombre del ejecutable de cada edición y registra los módulos activos junto al resultado.
