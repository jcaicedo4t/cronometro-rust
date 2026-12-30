CRONOMETRO RUST PARA WINDOWS

La aplicación es una ventana gráfica independiente e incluye:
- Iniciar y pausar.
- Reanudar después de pausar.
- Registrar vueltas.
- Reiniciar y borrar las vueltas.
- Tiempo con milisegundos.

COMO OBTENER EL EXE SIN INSTALAR RUST EN TU PC

Este paquete incluye una compilación automática con GitHub Actions.
No he podido adjuntar un EXE ya compilado desde este entorno porque aquí
no está instalado el compilador Rust ni hay una herramienta de compilación
Windows disponible.

1. Crea un repositorio en GitHub llamado cronometro-rust.
2. Sube el contenido de esta carpeta al repositorio.
3. Abre la pestaña Actions del repositorio.
4. Ejecuta "Build Windows EXE" (Run workflow).
5. Cuando termine, abre la ejecución y descarga el artefacto
   "cronometro-windows".
6. Extrae cronometro_rust.exe y ejecútalo con doble clic.

El EXE es independiente de Rust y Cargo. Windows puede mostrar una
advertencia de SmartScreen al ejecutar programas descargados; verifica
el origen antes de permitir su ejecución.
