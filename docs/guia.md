# Guía de GrowthDock

[Volver al README](../README.md) · [Descargar para Windows x64](https://github.com/fabricioplus/growthdock/releases/download/v0.1.3/GrowthDock_0.1.3_x64-setup.exe)

## Ajustes de GrowthDock 0.1.3

| Sección de Ajustes | Para qué sirve |
| --- | --- |
| **Apariencia** | Elige el borde, el tema, los iconos y el estilo de los indicadores. |
| **Ventanas** | Configura la agrupación, el indicador de ejecución, la visibilidad, la barra de Windows y el retardo de ocultación. |
| **Atajos** | Asigna un atajo de teclado, un botón del ratón o ambos para mostrar el dock. |
| **Indicadores** | Activa el monitor de IA y los sensores. Elige los discos y la ubicación del clima. |
| **Diagnóstico** | Activa el registro local de fallos de interfaz, cierres inesperados y cambios de foco. Revisa el informe antes de compartirlo. |

### Mostrar el dock con el teclado o el ratón

Abre **Ajustes → Atajos**. Puedes activar el ratón y el teclado de forma independiente. Ambos accesos vienen desactivados.

1. Pulsa **Detectar botón**. Tienes 12 segundos para presionar el botón del ratón que quieras usar. Con **Esc** cancelas la detección.
2. Comprueba qué aparece en **Mostrar el dock**. Puedes elegir el clic central, los laterales Atrás y Adelante o los botones 6, 7 y 8 cuando el controlador los comunica a Windows. Los clics izquierdo y derecho se reservan para el uso normal.
3. Si el programa del fabricante envía una combinación de teclas, aparecerá en **Atajo de teclado**. Revisa también el campo del ratón, porque guardar un atajo de teclado conserva cualquier botón que ya tuvieras asignado.
4. Pulsa **Guardar cambios**. El acceso muestra el dock durante al menos 2,5 segundos, incluso a pantalla completa. Si activaste la ocultación automática, mantén el cursor sobre la barra para seguir usándola.

![Ejemplo de la detección del botón 7 antes de guardar](assets/raton.png)

**¿No hay señal?** Algunos botones cambian los DPI o el perfil dentro del propio ratón. Si el software del fabricante permite reasignarlos, configura uno para que envíe `F13`, vuelve a GrowthDock y pulsa **Detectar botón**. El botón conserva su función en otras aplicaciones. Evita asignar una acción que interfiera con tu trabajo.

**Para elegir las teclas manualmente**, usa una tecla de función como `F8` o una combinación como `Ctrl + Alt + D`. Las letras, los números y el espacio requieren Ctrl, Alt o Win. Si Windows rechaza una combinación, el ajuste anterior se conserva. Para desactivar el teclado, pulsa **Quitar**. Para el ratón selecciona **Desactivado**. Guarda los cambios.

### Mostrar la bandeja de Windows en el dock

Activa **Ajustes → Indicadores → Bandeja**. Debajo de los accesos aparecen los iconos de las aplicaciones en segundo plano que GrowthDock puede detectar. Un clic intenta abrir la aplicación y el clic derecho muestra su menú si está disponible. La flecha permite consultar los iconos ocultos de Windows.

![Vista previa de la bandeja debajo del dock con aplicaciones de ejemplo](assets/bandeja.png)

A la derecha de esos iconos tienes accesos a red, sonido, Bluetooth, ajustes rápidos, notificaciones y escritorio. Puedes conservar la barra de tareas de Windows visible a la vez.

### Combinar los indicadores con los iconos

En **Apariencia → Estilo de los indicadores del dock**, **Tema predeterminado** sigue el tema de iconos. Por ejemplo, con Nexus Dark y los iconos minimalistas oscuros, el monitor de IA, los sensores, el plan de energía, las terminales, el clima y el reloj usan la misma base clara. **Tema original** conserva los colores y el diseño de los indicadores anteriores.

### Leer el consumo de IA

Pulsa el indicador de IA para abrir el monitor. Alterna entre **Usado** y **Disponible** para cambiar la lectura de los medidores. El nivel de alerta sigue dependiendo del consumo. El próximo reinicio considera los dos periodos de cada proveedor con seguimiento activo. Cambiar la vista no modifica las cuotas.

## Configurar el escritorio

Abre **Ajustes de GrowthDock**. En **Posición en pantalla** elige abajo, arriba, izquierda o derecha. En **Tema visual** puedes elegir Obsidian Glass, los dos modos minimalistas, Nexus Dark, Frosted Aero o Cyber Neon. Ajusta la separación del borde si el dock se superpone con la barra de Windows.

### Ocultar o mostrar los iconos del escritorio

En **Ajustes → Ventanas → Iconos del escritorio** pulsa **Ocultar iconos** o **Mostrar iconos**. El cambio se aplica de inmediato en el Explorador de Windows y no se deshace al cancelar el formulario. Puedes revertirlo aunque GrowthDock esté cerrado con un clic derecho en el escritorio, en **Ver → Mostrar iconos del escritorio**. Los archivos y accesos directos se conservan.

![Ajustes de visibilidad del escritorio en modo de demostración](assets/escritorio.png)

### Terminales y servicios

Abre **Terminales** en el dock. Si no aparece, activa **Ajustes → Indicadores → Puertos / Dev**. La vista **Desarrollo** muestra servidores de desarrollo detectados. **Todos** añade otros puertos TCP en escucha, salvo procesos de sistema excluidos.

![Ejemplo de puertos agrupados por proyecto y servicio](assets/terminales.png)

- Busca por puerto, nombre, editor, servicio o PID. El nombre de proyecto y el framework aparecen cuando se pueden inferir. Si faltan, usa el ejecutable y el PID para reconocerlos.
- Cada grupo contiene puertos de un mismo proceso o procesos de desarrollo que comparten un antecesor compatible. Compartir editor por sí solo no agrupa proyectos. Buscar un puerto conserva el resto del grupo a la vista.
- **Copiar** copia la URL de localhost. **Abrir** intenta acceder por HTTP. Algunos servicios, como bases de datos, necesitan su propio cliente.
- **Detener grupo** cierra los procesos indicados, incluidas todas sus conexiones. Guarda tu trabajo y comprueba los PID antes de confirmar. GrowthDock comprueba de nuevo la identidad de los procesos y sus puertos. Si la lista cambió, usa **Actualizar**. Los servicios administrados por Windows y los procesos sin identificación suficiente quedan en modo de solo lectura.

## Qué puedes hacer

- **Organizar ventanas**. Arrastra aplicaciones y carpetas al dock, fija accesos, agrupa ventanas de la misma aplicación y elige en qué borde de la pantalla se muestra.
- **Personalizar la apariencia**. Ajusta el tamaño de los iconos, la ampliación al pasar el cursor, la opacidad, los reflejos y los temas de color e iconos.
- **Usar la barra de tareas de Windows**. Puedes ocultarla desde los ajustes. Para recuperarla, abre el menú de GrowthDock en la bandeja y selecciona **Restaurar barra de Windows (Emergencia)**. Al salir normalmente, GrowthDock intenta recuperar la preferencia anterior.
- **Consultar el equipo**. Activa el reloj, los indicadores de CPU, GPU, RAM y discos, el clima o el plan de energía. La disponibilidad de las métricas depende del equipo.
- **Terminales y servidores locales**. Fija Windows Terminal o PowerShell al dock. Activa **Indicadores → Puertos / Dev** para mostrar el contador de terminales. Revisa los puertos TCP en escucha, abre o copia la URL local y detén un proceso. Comprueba el PID antes de detenerlo, porque la acción finaliza todo el proceso.
- **Revisar el uso de IA**. Abre el monitor desde el dock para consultar las ventanas de consumo, el porcentaje utilizado y el tiempo hasta el próximo reinicio. Los contadores dependen de los datos que exponga cada herramienta. Reiniciar un contador local no modifica la cuota de una cuenta.

## Cambiar de sesión

Si tienes dos proyectos abiertos en Windsurf o Antigravity, usa el modo de ventanas apiladas. Pasa el puntero por el icono del editor y busca el título del proyecto. Haz clic en la fila para traer esa ventana al frente. La **×** de la derecha cierra la ventana. También puedes hacer clic varias veces en el icono para recorrer el grupo.

Si una sesión no responde, comprueba primero que la ventana todavía aparece en `Alt + Tab`. Si el problema se repite, [abre una incidencia](https://github.com/fabricioplus/growthdock/issues/new) con la versión de Windows, el editor y los pasos que seguiste. Omite las rutas personales de los títulos.

### Informar de un error o cierre inesperado

1. En **Ajustes → Diagnóstico** activa el registro local. Viene desactivado y el cambio es inmediato. Queda activo entre reinicios hasta que lo desactives.
2. Reproduce el fallo. Si GrowthDock se cierra, vuelve a abrirlo. Una marca de sesión permite reconocer un cierre anormal, incluido un cierre forzado.
3. Pulsa **Actualizar** y revisa el informe. Incluye la versión, el estado de la barra, la pantalla y los eventos técnicos de activación, interfaz o fallo. **Copiar informe** excluye las rutas, títulos de ventana y datos de cuenta. El archivo local de la carpeta puede contener más detalles.
4. **Informar en GitHub** abre un formulario vacío. Pega únicamente el contenido que quieras hacer público y describe qué esperabas. GrowthDock no sube los registros.
5. Apaga el registro cuando termines. **Limpiar** borra los eventos del archivo local y de la vista.

![Panel de diagnóstico con datos de ejemplo](assets/diagnostico.png)

## Datos e integraciones

El seguimiento local está activo de forma predeterminada. Usa **Pausar** o **Reanudar** en cada tarjeta para controlar las consultas de ese proveedor. Al pausar se conservan los últimos valores y los reinicios de ciclo programados.

| Proveedor | Fuente de información | Integración opcional |
| --- | --- | --- |
| Codex | Sesiones en `~/.codex/sessions` y consultas a `codex app-server` | No requiere instalar un puente |
| Claude Code | Actividad en `~/.claude/projects` | `statusLine` comunica las cuotas disponibles a GrowthDock |
| Gemini / Antigravity | `agy usage --json` cuando está disponible o actividad local en `~/.gemini` | El comando de PowerShell `AfterModel` registra fecha y modelo para contar solicitudes |

El escaneo inicial no instala ni retira integraciones. **Activar integración** solicita confirmación antes de editar `~/.claude/settings.json` o `~/.gemini/settings.json`. Si el archivo ya existe, se conserva una copia inicial llamada `settings.json.growthdock.bak` en la misma carpeta. En Claude Code, GrowthDock sustituye la línea de estado y guarda la anterior para restaurarla al quitar la integración.

Pausar la lectura de datos deja los comandos instalados en cada herramienta. Usa **Quitar integración** antes de mover o desinstalar GrowthDock. Si el seguimiento está en pausa, reanúdalo para acceder al botón.

### Almacenamiento y red

- La configuración, los diagnósticos, los datos de los puentes y la caché de iconos se guardan en `%APPDATA%\GrowthDock\`. Si `config.json` es inválido, GrowthDock conserva el original como `config.json.<id>.bak` antes de crear los valores iniciales.
- **La clave opcional de Meteum se guarda en texto claro en `config.json`**. Evita compartir esa carpeta, los registros o los respaldos. El campo de la interfaz oculta la clave y la vista previa del navegador no la guarda.
- El clima puede enviar la ubicación consultada a Open-Meteo o Nominatim. Con una clave configurada, también se consulta la API meteorológica de Yandex.
- Los iconos y las fuentes externas pueden generar solicitudes a jsDelivr y Simple Icons. Los nombres de iconos solicitados pueden indicar qué aplicaciones usas. Las herramientas de IA pueden consultar sus respectivos servicios al actualizar las cuotas.

## Antes de desinstalar

1. Quita las integraciones opcionales de Claude Code y Gemini que hayas activado.
2. Si ocultaste la barra de tareas, restáurala desde la bandeja de Windows.
3. Sal de GrowthDock desde la bandeja y desinstálalo desde **Configuración → Aplicaciones** de Windows.
