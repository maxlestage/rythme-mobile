# Rythme Mobile

**Apps móviles en un solo archivo Rythme, para Android y iPhone.** La
herramienta y los motores están escritos en Rust: sin Java, sin Kotlin, sin
Swift, sin JavaScript, sin proyecto Xcode, sin archivo de configuración.

**Sitio: [https://rythme-mobile-37469adf32a8.herokuapp.com/es](https://rythme-mobile-37469adf32a8.herokuapp.com/es)** · [English](README.md) · [Français](README.fr.md)

Toda la app cabe en [`template/app.ry`](template/app.ry): 20 líneas.

## Desde un teléfono, sin ordenador

1. Crea un repositorio en github.com y añade los archivos de
   [`template/`](template) (`app.ry` y `.github/workflows/app.yml`
   bastan).
2. Mientras el repositorio de Rythme sea privado, añade un secreto
   `REPOS_TOKEN` a tu repositorio (Settings, Secrets and variables, Actions):
   un token de GitHub que pueda leer `maxlestage/Rythme`.
3. Edita `app.ry` en el navegador y confirma (*Commit changes*).
4. La pestaña **Actions** comprueba, prueba, construye el APK en Linux y el
   IPA en un Mac de GitHub, y publica ambos en las **Releases**. En Android,
   toca el `.apk`; para el iPhone, ver más abajo.

El APK y el IPA de la plantilla están en las
[Releases de este repositorio](https://github.com/maxlestage/rythme-mobile/releases).

## Con un ordenador

```sh
cargo install --locked --git https://github.com/maxlestage/rythme-mobile rymo
rymo new mi_app && cd mi_app
rymo run              # la app en una ventana
rymo check            # los errores, con su ayuda
rymo test             # las pruebas
rymo doctor           # lo que falta para Android e iOS
rymo build android    # dist/mi_app.apk
rymo build ios        # dist/mi_app.ipa (en un Mac; --simulator para el simulador)
```

¿Un icono? Pon `icon.png` (cuadrado, 1024 × 1024) junto a `app.ry`; si no,
Rythme dibuja uno con la primera letra del nombre de la app.

## Cómo funciona

- Una app es un programa Rythme normal: `app` para apps con widgets, `play`
  para dibujos y juegos 2D.
- [`crates/rymo`](crates/rymo) es la herramienta de línea de comandos, en Rust.
- [`crates/rymo-android`](crates/rymo-android) es el motor de Android, en
  Rust, sobre la `NativeActivity` de Android; [`crates/rymo-ios`](crates/rymo-ios)
  el motor de iOS, en Rust, sobre UIKit (crates objc2). Un toque es un clic;
  dos dedos muestran el teclado; el botón atrás de Android cierra la app.
- [`site/`](site) es el sitio de presentación, en Rythme con Facile.

## En iPhone

Apple solo instala apps firmadas. Tres maneras, sin Mac propio:

- **TestFlight** (cuenta Apple Developer), con una sola clave de la API de
  App Store Connect: en App Store Connect, *Usuarios y acceso*,
  *Integraciones*, *API de App Store Connect*, crea una clave de equipo con
  acceso **Admin**; da su ID, el ID del emisor y el texto del `.p8` como
  secretos `APP_STORE_CONNECT_KEY_ID`, `APP_STORE_CONNECT_ISSUER_ID` y
  `APP_STORE_CONNECT_KEY`, y el bundle id como variable `APP_ID`. El workflow
  registra el bundle id, hace que Apple cree el certificado y el perfil
  (guardados cifrados en la rama `ios-signing`), firma la app y la envía a
  TestFlight. Una sola vez, crea la app en App Store Connect (*Apps*, *+*,
  *Nueva app*, con ese bundle id): la API no puede.
- **SideStore** o **AltStore** (Apple ID gratuito): instalan el `.ipa` de las
  Releases firmándolo con tu Apple ID (cada 7 días).
- En el **simulador** de Xcode, en un Mac: `rymo build ios --simulator`.

Licencia [MIT](LICENSE).
