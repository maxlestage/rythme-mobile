# My Rythme app

The whole app is `app.ry`. Each push builds it for Android: the APK is in
the **Releases** of this repository.

## Without a computer

1. While Rythme's repository is private: add a `REPOS_TOKEN` secret (Settings,
   Secrets and variables, Actions), a GitHub token that can read it.
2. Edit `app.ry` on github.com (the pencil icon), then *Commit changes*.
3. Open the **Actions** tab: the build takes a few minutes.
4. Open **Releases** on the phone and tap the `.apk` to install it
   (Android asks once to allow installs from the browser).

## With a computer

```sh
rymo run              # the app in a window
rymo check            # the mistakes, with their help
rymo build android    # dist/<app>.apk
```

---

**Français.** Toute l'appli est dans `app.ry`. Modifiez-le sur github.com
depuis le téléphone : chaque envoi construit l'APK, à installer depuis les
**Releases**.

**Español.** Toda la app está en `app.ry`. Edítalo en github.com desde el
móvil: cada envío construye el APK, que se instala desde las **Releases**.
