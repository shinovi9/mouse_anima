# Formato de paquete

Un tema es un archivo ZIP (normalmente con extensión `.zip`) cuya raíz contiene
dos documentos JSON y una carpeta de recursos:

```text
tema.zip
├── theme.json
├── metadata.json
└── assets/
    ├── normal.png
    ├── texto.png
    └── cambio.png
```

Las rutas de textura son relativas a la raíz del ZIP y comienzan con `assets/`.
No deben contener rutas absolutas ni segmentos `.` o `..`.

## `theme.json`

```json
{
  "format_version": 1,
  "cursors": [
    {
      "role": "default",
      "animation": {
        "looped": true,
        "frames": [
          {
            "texture": "assets/normal.png",
            "duration_ms": 100,
            "hotspot_x": 2,
            "hotspot_y": 2
          }
        ]
      }
    },
    {
      "role": "text",
      "animation": {
        "looped": true,
        "frames": [
          {
            "texture": "assets/texto.png",
            "duration_ms": 100,
            "hotspot_x": 4,
            "hotspot_y": 12
          }
        ]
      }
    }
  ],
  "transitions": [
    {
      "from": "default",
      "to": "text",
      "animation": {
        "looped": false,
        "frames": [
          {
            "texture": "assets/cambio.png",
            "duration_ms": 120,
            "hotspot_x": 2,
            "hotspot_y": 2
          }
        ]
      }
    }
  ]
}
```

### Campos

- `format_version`: versión del esquema. La versión actual es `1`.
- `cursors`: estados de cursor. `role` identifica el estado y `animation`
  contiene sus fotogramas.
- `transitions`: animaciones dirigidas desde `from` hasta `to`. Los roles deben
  corresponder a estados del paquete al usarlas con consumidores propios.
- `animation.looped`: preferencia de repetición.
- `frames`: lista ordenada de fotogramas. Debe contener al menos uno.
- `texture`: referencia a una imagen incluida en `assets/`.
- `duration_ms`: duración positiva en milisegundos.
- `hotspot_x`, `hotspot_y`: coordenadas del punto activo en píxeles.

Roles habituales incluyen `default`, `help`, `appstarting`, `wait`, `crosshair`,
`text`, `hand`, `no`, `resize-vertical`, `resize-horizontal`, `move` y `busy`.
Los nombres distinguen estados y se escriben en minúsculas.
El estado `click` es una extensión del paquete Michito Nocturno: modela la
secuencia de toque para los consumidores de Mouse Anima. Los sistemas
operativos no exponen un evento global estándar de clic para un tema de cursor,
así que instalar el paquete no activa esa secuencia en todo el escritorio.

## `metadata.json`

```json
{
  "name": "Mi tema",
  "author": "Autor",
  "version": "1.0.0",
  "description": "Descripción del tema"
}
```

El editor valida la versión, el nombre, las referencias a recursos, las rutas
seguras y la duración de cada fotograma antes de exportar o instalar. Los
paquetes importados están limitados a 512 MiB de contenido descomprimido.
