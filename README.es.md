# Rythme Mobile

**Apps móviles en un solo archivo Rythme.** La herramienta y el motor de
Android están escritos en Rust: sin Java, sin Kotlin, sin JavaScript, sin
archivo de configuración.

**Sitio: [https://rythme-mobile-37469adf32a8.herokuapp.com/es](https://rythme-mobile-37469adf32a8.herokuapp.com/es)** · [English](README.md) · [Français](README.fr.md)

Toda la app cabe en [`template/app.ry`](template/app.ry): 20 líneas.

## Desde un teléfono, sin ordenador

1. Crea un repositorio en github.com y añade los archivos de
   [`template/`](template) (`app.ry` y `.github/workflows/android.yml`
   bastan).
2. Mientras el repositorio de Rythme sea privado, añade un secreto
   `REPOS_TOKEN` a tu repositorio (Settings, Secrets and variables, Actions):
   un token de GitHub que pueda leer `maxlestage/Rythme`.
3. Edita `app.ry` en el navegador y confirma (*Commit changes*).
4. La pestaña **Actions** comprueba, prueba y construye el APK, y lo publica
   en las **Releases**. Abre la release en el teléfono y toca el `.apk`.

El APK de la plantilla está en las
[Releases de este repositorio](https://github.com/maxlestage/rythme-mobile/releases).

## Con un ordenador

```sh
cargo install --locked --git https://github.com/maxlestage/rythme-mobile rymo
rymo new mi_app && cd mi_app
rymo run              # la app en una ventana
rymo check            # los errores, con su ayuda
rymo test             # las pruebas
rymo doctor           # lo que falta para construir para Android
rymo build android    # dist/mi_app.apk
```

## Cómo funciona

- Una app es un programa Rythme normal: `app` para apps con widgets, `play`
  para dibujos y juegos 2D.
- [`crates/rymo`](crates/rymo) es la herramienta de línea de comandos, en Rust.
- [`crates/rymo-android`](crates/rymo-android) es el motor de Android, en
  Rust, sobre la `NativeActivity` de Android. Un toque es un clic; dos dedos
  muestran el teclado; el botón atrás cierra la app.
- [`site/`](site) es el sitio de presentación, en Rythme con Facile.

El iPhone llegará más adelante: ver la [hoja de ruta](ROADMAP.md).
Licencia [MIT](LICENSE).
