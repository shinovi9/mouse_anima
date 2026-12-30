# Notas por plataforma

La edición y la exportación del formato ZIP están disponibles en las plataformas
de escritorio compatibles con `eframe`. La instalación genera recursos nativos
y, por tanto, varía por sistema.

## Windows

La app instala archivos `.cur` y `.ani` en el directorio de datos del usuario y
actualiza los roles estándar compatibles con el registro del usuario actual.
Los nombres de estado que no tienen equivalencia configurada se conservan en el
paquete, pero no se aplican al sistema.

## Linux

La app escribe cursores Xcursor en `~/.local/share/icons/<tema>/cursors`. Intenta
activar el tema en GNOME mediante `gsettings`. En otros entornos de escritorio,
selecciona el tema desde el panel de apariencia del escritorio.

## macOS

macOS no ofrece en esta app una instalación de temas de cursor del sistema. Se
puede crear, editar y exportar el paquete ZIP.

## Límites de formatos nativos

El paquete conserva transiciones y la preferencia `looped`. Los formatos de
cursor del sistema no tienen una representación común de transiciones y pueden
reproducir animaciones repetidamente aunque el paquete indique lo contrario.
Tampoco notifican a un tema de cursor cada clic del usuario. En Michito
Nocturno, el estado `click` se representa en el paquete y la app lo muestra en
la previsualización cuando haces clic dentro de su ventana; la instalación
nativa no puede activar la animación de la patita en otras aplicaciones.
