# Guía de GrowthDock

[Volver al README](../README.md) · [Descargar para Windows x64](https://github.com/fabricioplus/growthdock/releases/download/v0.1.4/GrowthDock_0.1.4_x64-setup.exe)

## Ajustes de GrowthDock 0.1.4

| Sección de Ajustes | Para qué sirve |
| --- | --- |
| **Apariencia** | Elige el borde, el tema, los iconos y el estilo de los indicadores. |
| **Ventanas** | Configura la agrupación, el indicador de ejecución, la visibilidad, la barra de Windows y el retardo de ocultación. |
| **Atajos** | Asigna un atajo de teclado, un botón del ratón o ambos para mostrar el dock. |
| **Indicadores** | Activa el monitor de IA y los sensores. Elige los discos y la ubicación del clima. |
| **Medidores IA** | Elige por separado Codex, Claude Code, Antigravity, Gemini Chat y Gemini CLI. |
| **Diagnóstico** | Activa el registro local de fallos de interfaz, cierres inesperados y cambios de foco. Revisa el informe antes de compartirlo. |

### Ocultar el dock con clics o al alejar el cursor

En **Ajustes → Ventanas → Al hacer clic fuera del dock** elige un modo y pulsa **Guardar cambios**.

| Modo | Qué desencadena la ocultación |
| --- | --- |
| **Clásica** | Los clics externos mantienen el dock visible. Activa el temporizador si quieres ocultarlo al alejarte. |
| **Inteligente** · inicial | Dos clics completos del botón principal fuera del dock, con un segundo como máximo entre ellos. Pueden estar en lugares distintos. |
| **Inmediata** | Un clic completo del botón principal fuera del dock. |

En los dos últimos modos, GrowthDock oculta la ventana al soltar el botón que completa el gesto. El segundo es el plazo para dar el siguiente clic. No se añade una espera después. Los arrastres, los menús, el cambio de orden y los paneles abiertos quedan protegidos.

**Ocultar al alejar el cursor** funciona por separado. Puedes usar los clics con ese interruptor apagado. Al activarlo, elige de **0,3 a 8 segundos**. Si quieres que la barra se quede fija, elige **Clásica** y apaga el temporizador.

Para recuperarla, acerca el cursor al borde del monitor principal. Si ya estaba allí al ocultarla, retíralo y vuelve a acercarlo. También puedes usar el atajo o botón asignado. El borde responde con las ventanas habituales maximizadas y respeta el bloqueo de pantalla completa.

### Organizar los iconos y las sesiones

En **Ajustes → Ventanas** puedes activar **Bloquear posición de los iconos**. También puedes cambiarlo con un clic derecho en el dock. El bloqueo conserva el orden y permite seguir abriendo aplicaciones, editar sus accesos o añadir otros al final.

- **Con el ratón**, arrastra un icono hasta la marca de inserción y suéltalo. Pulsa **Esc** para cancelar.
- **Con el teclado**, selecciona el icono con **Tab**. También puedes hacer clic derecho sobre él y elegir **Mover con flechas**. Usa **← / →** si el dock es horizontal y **↑ / ↓** si es vertical. Pulsa **Esc** para terminar.
- **Los accesos fijados** conservan su posición al reiniciar. Las aplicaciones sin fijar se ordenan dentro de su propio grupo mientras permanecen abiertas. Si quieres conservar una de ellas, haz clic derecho y elige **Fijar esta app en el Dock**.

En el modo **Apilar en un icono**, pasa el cursor sobre una aplicación con varias ventanas. La rueda del ratón recorre la lista mientras el título, el contador y el botón **+ Nueva** permanecen visibles. El botón aparece cuando GrowthDock conoce la ruta para iniciar otra instancia.

### Mostrar el dock con el teclado o el ratón

Abre **Ajustes → Atajos**. Puedes activar el ratón y el teclado de forma independiente. Ambos accesos vienen desactivados.

1. Pulsa **Detectar botón**. Tienes 12 segundos para presionar el botón del ratón que quieras usar. Con **Esc** cancelas la detección.
2. Comprueba qué aparece en **Mostrar el dock**. Puedes elegir el clic central, los laterales Atrás y Adelante o los botones 6, 7 y 8 cuando el controlador los comunica a Windows. Los clics izquierdo y derecho se reservan para el uso normal.
3. Si el programa del fabricante envía una combinación de teclas, aparecerá en **Atajo de teclado**. Revisa también el campo del ratón, porque guardar un atajo de teclado conserva cualquier botón que ya tuvieras asignado.
4. Pulsa **Guardar cambios**. El atajo permite mostrar el dock incluso a pantalla completa. En el escritorio puedes volver a ocultarlo mediante clics. Si activaste la ocultación automática, mantén el cursor sobre la barra para seguir usándola.

**Juegos a pantalla completa.** Cuando el juego está en primer plano, mover el cursor al borde deja la barra oculta y los clics pasan al juego. En Dota 2 se aplica también en modo ventana. Para abrir el dock durante la partida, usa el atajo o el botón asignado. Si el juego sigue activo, el dock se oculta de nuevo tras 2,5 segundos aunque el cursor permanezca en el borde. Al volver al escritorio con **Alt+Tab**, el borde recupera su función habitual.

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

![Ajustes de visibilidad, clics, bloqueo de iconos y escritorio en modo de demostración](assets/ventanas.png)

### Terminales y servicios

Abre **Terminales** en el dock. Si no aparece, activa **Ajustes → Indicadores → Puertos / Dev**. La vista **Desarrollo** muestra servidores de desarrollo detectados. **Todos** añade otros puertos TCP en escucha, salvo procesos de sistema excluidos.

![Vista compacta con una fila por proceso y sus puertos](assets/terminales-compactas.png)

- Busca por puerto, nombre, editor, servicio o PID. El nombre de proyecto y el framework aparecen cuando se pueden inferir. Si faltan, usa el ejecutable y el PID para reconocerlos.
- Cada fila corresponde a un PID. Si un proceso escucha en varios puertos, elige el puerto en esa fila. Puedes filtrar por PID sin perder las otras direcciones del proceso.
- **Copiar** copia la URL de localhost. **Abrir** intenta acceder por HTTP. Algunos servicios, como bases de datos, necesitan su propio cliente.
- **Detener** afecta al proceso de la fila y a todas sus conexiones. Cuando hay un grupo compatible, marca **Incluir los procesos relacionados** para ampliar el cierre. Compartir editor por sí solo no agrupa proyectos. Guarda tu trabajo y comprueba los PID antes de confirmar. GrowthDock comprueba de nuevo la identidad de los procesos y sus puertos. Si la lista cambió, usa **Actualizar**. Los servicios administrados por Windows y los procesos sin identificación suficiente quedan en modo de solo lectura.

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

Abre **Ajustes → Medidores IA**, elige los servicios y pulsa **Guardar cambios**. Puedes activar a la vez Gemini Chat, Antigravity y Gemini CLI. El dock compacto usa dos columnas cuando hay más de tres servicios. **Mostrar en el dock** controla la visibilidad de todo el grupo. El interruptor individual decide si GrowthDock lee y muestra ese servicio.

![Cinco servicios configurables en Medidores IA, con datos de demostración](assets/ajustes-ia.png)

El monitor identifica el origen de cada lectura. **Oficial** indica una cuota recibida del proveedor, **Local** identifica un dato leído de una sesión o un contador del equipo y **Manual** señala un porcentaje que registraste tú. **Guardada** indica que se conserva un dato anterior. Comprueba cuándo se actualizó la lectura. Una raya significa que todavía faltan datos o que la lectura venció.

### Terminales

- **Codex**. Pulsa **Mostrar en la terminal** en su tarjeta y vuelve a abrir Codex CLI. GrowthDock añade los campos `five-hour-limit` y `weekly-limit` a `[tui].status_line` en `~/.codex/config.toml` o en `CODEX_HOME`. Respeta los otros campos y `notify`. Puedes personalizarlos con [`/statusline`](https://developers.openai.com/codex/cli/slash-commands/). Codex muestra lo disponible cuando lo comunica la cuenta. El dock muestra el consumo de Codex vinculado a tu plan de ChatGPT. Busca `rate_limits` en los últimos 256 KiB de hasta cuatro sesiones recientes y reutiliza las lecturas sin cambios. El chat general de ChatGPT queda fuera de esta medición.
- **Claude Code**. Conecta `statusLine` desde el monitor. GrowthDock conserva la línea anterior, que podrás restaurar desde **Quitar integración**. Después de usar Claude Code verás los periodos que comunique tu cuenta.
- **Antigravity**. **Conectar Antigravity** utiliza la [barra de estado](https://antigravity.google/docs/cli/statusline/) en `~/.gemini/antigravity-cli/settings.json`. La integración conserva la barra integrada y respeta otras barras personalizadas. Lee solo los porcentajes de los modelos Gemini. Sin esa conexión, **Actualizar** intenta [`agy usage --json`](https://antigravity.google/docs/cli/commands/usage/) si está disponible. Durante la actualización automática GrowthDock solo consulta datos locales. Sin la herramienta, usa **Registrar sin CLI**.
- **Gemini CLI**. Para cuentas con acceso, **Conectar Gemini CLI** instala un [comando AfterModel](https://geminicli.com/docs/hooks/reference/) en `~/.gemini/settings.json`. Registra hora y modelo y cuenta las llamadas de las últimas 24 horas. Una pregunta puede generar varias llamadas. Si antes instalaste el puente de PowerShell, quítalo y vuelve a conectar Gemini CLI para usar el ejecutable nativo.

Las integraciones piden confirmación antes de editar los archivos. Ciérralas con **Quitar integración** antes de mover o desinstalar GrowthDock. Si el medidor está oculto o en pausa, actívalo para acceder al botón. Pausar el medidor detiene las lecturas de GrowthDock. Los comandos de terminal configurados siguen asociados a sus herramientas.

### Cuenta personal de Google

En **Gemini Chat → Abrir Gemini**, visita **Configuración → Límites de uso** según la [ayuda de Gemini](https://support.google.com/gemini/answer/16275805?hl=es). Usa **Registrar cuota**, indica si copiaste el porcentaje usado o el disponible e introduce uno o ambos periodos. Puedes pegar `72 %` o escribir `72`. Si elegiste disponible, verás un 28 % usado. El reinicio es opcional y se interpreta en la hora local. Al vencer, vuelve a registrar la lectura. Este flujo funciona sin instalar Gemini CLI ni acceder a las cookies del navegador.

El mismo formulario permite anotar cuotas de Antigravity por separado. Una lectura posterior de Antigravity puede actualizar su propia tarjeta. Los contadores locales y las lecturas manuales solo modifican lo que muestra GrowthDock.

### Almacenamiento y red

- La configuración, los diagnósticos, los datos de los puentes y la caché de iconos se guardan en `%APPDATA%\GrowthDock\`. Si `config.json` es inválido, GrowthDock conserva el original como `config.json.<id>.bak` antes de crear los valores iniciales.
- **La clave opcional de Meteum se guarda en texto claro en `config.json`**. Evita compartir esa carpeta, los registros o los respaldos. El campo de la interfaz oculta la clave y la vista previa del navegador no la guarda.
- El clima puede enviar la ubicación consultada a Open-Meteo o Nominatim. Con una clave configurada, también se consulta la API meteorológica de Yandex.
- Los iconos y las fuentes externas pueden generar solicitudes a jsDelivr y Simple Icons. Los nombres de iconos solicitados pueden indicar qué aplicaciones usas. Las herramientas de IA pueden consultar sus respectivos servicios al actualizar las cuotas.

## Antes de desinstalar

1. Desde el monitor, retira las integraciones opcionales que hayas activado para tus herramientas de IA.
2. Si ocultaste la barra de tareas, restáurala desde la bandeja de Windows.
3. Sal de GrowthDock desde la bandeja y desinstálalo desde **Configuración → Aplicaciones** de Windows.
