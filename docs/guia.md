# Guía de GrowthDock

[Volver al README](../README.md) · [Descargar para Windows x64](https://github.com/fabricioplus/growthdock/releases/download/v0.1.0/GrowthDock_0.1.0_x64-setup.exe)

## Novedades de la versión local 0.1.1

El instalador público de la versión 0.1.0 conserva la interfaz anterior. Estas opciones corresponden al código de la versión 0.1.1.

| Sección de Ajustes | Para qué sirve |
| --- | --- |
| **Apariencia** | Elige el borde, el tema, los iconos y el estilo de los indicadores. |
| **Ventanas** | Configura la agrupación, el indicador de ejecución, la visibilidad, la barra de Windows y el retardo de ocultación. |
| **Atajos** | Asigna un atajo de teclado, un botón del ratón o ambos para mostrar el dock. |
| **Indicadores** | Activa el monitor de IA y los sensores. Elige los discos y la ubicación del clima. |
| **Diagnóstico** | Consulta los eventos de Windows, la barra y las integraciones. Revisa los datos personales antes de compartirlos. |

### Mostrar el dock con el teclado o el ratón

1. Abre **Ajustes → Atajos**. Ambos accesos vienen desactivados.
2. Para una sola tecla, elige una de función, por ejemplo `F8`. También puedes elegir modificadores y una tecla, como `Ctrl + Alt + D`. Las letras, números y el espacio requieren Ctrl, Alt o Win. Si Windows rechaza una combinación, elige otra. El ajuste anterior se conserva.
3. En **Botón del ratón**, elige el clic central o uno de los dos botones laterales. El botón conserva su acción en otras aplicaciones. Para botones adicionales puedes asignar el atajo de teclado en el software del ratón.
4. Pulsa **Guardar cambios**. El acceso muestra el dock durante al menos 2,5 segundos. Si activaste la ocultación automática, mantén el cursor sobre la barra para seguir usándola. En pantalla completa puedes invocarla temporalmente.

Para desactivar el teclado, pulsa **Quitar**. Para el ratón selecciona **Desactivado**. Guarda los cambios.

### Combinar los indicadores con los iconos

En **Apariencia → Estilo de los indicadores del dock**, **Tema predeterminado** sigue el tema de iconos. Por ejemplo, con Nexus Dark y los iconos minimalistas oscuros, el monitor de IA, los sensores, el plan de energía, las terminales, el clima y el reloj usan la misma base clara. **Tema original** conserva los colores y el diseño de los indicadores anteriores.

### Leer el consumo de IA

Pulsa el indicador de IA para abrir el monitor. Alterna entre **Usado** y **Disponible** para cambiar la lectura de los medidores. El nivel de alerta sigue dependiendo del consumo. El próximo reinicio considera los dos periodos de cada proveedor con seguimiento activo. Cambiar la vista no modifica las cuotas.

## Configurar el escritorio

Abre **Ajustes de GrowthDock**. En **Posición en pantalla** elige abajo, arriba, izquierda o derecha. En **Tema visual** puedes elegir Obsidian Glass, los dos modos minimalistas, Nexus Dark, Frosted Aero o Cyber Neon. Ajusta la separación del borde si el dock se superpone con la barra de Windows.

## Qué puedes hacer

- **Organizar ventanas**. Arrastra aplicaciones y carpetas al dock, fija accesos, agrupa ventanas de la misma aplicación y elige en qué borde de la pantalla se muestra.
- **Personalizar la apariencia**. Ajusta el tamaño de los iconos, la ampliación al pasar el cursor, la opacidad, los reflejos y los temas de color e iconos.
- **Usar la barra de tareas de Windows**. Puedes ocultarla desde los ajustes. Para recuperarla, abre el menú de GrowthDock en la bandeja y selecciona **Restaurar barra de Windows (Emergencia)**. Al salir normalmente, GrowthDock intenta recuperar la preferencia anterior.
- **Consultar el equipo**. Activa el reloj, los indicadores de CPU, GPU, RAM y discos, el clima o el plan de energía. La disponibilidad de las métricas depende del equipo.
- **Trabajar con servidores locales**. Revisa los puertos TCP en escucha, abre o copia la URL local y detén un proceso. Comprueba el PID antes de detenerlo, porque la acción finaliza todo el proceso.
- **Revisar el uso de IA**. Abre el monitor desde el dock para consultar las ventanas de consumo, el porcentaje utilizado y el tiempo hasta el próximo reinicio. Los contadores dependen de los datos que exponga cada herramienta. Reiniciar un contador local no modifica la cuota de una cuenta.

## Cambiar de sesión

Si tienes dos proyectos abiertos en Windsurf o Antigravity, usa el modo de ventanas apiladas. Pasa el puntero por el icono del editor y busca el título del proyecto. Haz clic en la fila para traer esa ventana al frente. La **×** de la derecha cierra la ventana. También puedes hacer clic varias veces en el icono para recorrer el grupo.

Si una sesión no responde, comprueba primero que la ventana todavía aparece en `Alt + Tab`. Si el problema se repite, [abre una incidencia](https://github.com/fabricioplus/growthdock/issues/new) con la versión de Windows, el editor y los pasos que seguiste. Omite las rutas personales de los títulos.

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
